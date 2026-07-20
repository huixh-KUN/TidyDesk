pub mod start_menu;
pub mod watcher;
pub mod file_scanner;

use crate::db::models::*;
use crate::db::Database;
use crate::scanner::start_menu::ShortcutInfo;
use crate::scanner::watcher::WatchEvent;

pub fn to_pinyin(text: &str) -> (String, String) {
    use pinyin::ToPinyin;

    let full = text
        .chars()
        .filter_map(|c| c.to_pinyin())
        .map(|p| p.plain().to_string())
        .collect::<Vec<_>>()
        .join("");

    let acronym = text
        .chars()
        .filter_map(|c| c.to_pinyin())
        .map(|p| p.plain().chars().next().unwrap_or(' '))
        .collect::<String>();

    (full, acronym)
}

fn shortcut_to_item(sc: ShortcutInfo, source: &str) -> Item {
    let (pinyin, acronym) = to_pinyin(&sc.display_name);
    Item {
        id: None,
        name: sc.display_name,
        pinyin,
        acronym,
        path: sc.target_path,
        icon_path: sc.icon_path,
        item_type: ItemType::Application.as_str().to_string(),
        source: source.to_string(),
        frequency: 0,
        last_launched: None,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
    }
}

fn merge_deduped(start_menu: Vec<ShortcutInfo>, desktop: Vec<ShortcutInfo>) -> Vec<Item> {
    let mut seen = std::collections::HashSet::new();
    let mut items = Vec::new();

    for sc in start_menu {
        let key = format!("{}|{}", sc.display_name.to_lowercase(), sc.target_path.to_lowercase());
        if seen.insert(key) {
            items.push(shortcut_to_item(sc, ItemSource::StartMenu.as_str()));
        }
    }
    for sc in desktop {
        let key = format!("{}|{}", sc.display_name.to_lowercase(), sc.target_path.to_lowercase());
        if seen.insert(key) {
            items.push(shortcut_to_item(sc, ItemSource::Desktop.as_str()));
        }
    }

    items
}

pub struct ScanManager {
    pub db: std::sync::Arc<Database>,
    pub index: std::sync::Arc<crate::search::memory::MemoryIndex>,
    pub scan_folders: std::sync::Mutex<crate::commands::settings::ScanFolders>,
}

impl ScanManager {
    pub fn new(db: std::sync::Arc<Database>, index: std::sync::Arc<crate::search::memory::MemoryIndex>) -> Self {
        ScanManager {
            db,
            index,
            scan_folders: std::sync::Mutex::new(crate::commands::settings::ScanFolders::default()),
        }
    }

    pub fn set_scan_folders(&self, folders: crate::commands::settings::ScanFolders) {
        if let Ok(mut f) = self.scan_folders.lock() {
            *f = folders;
        }
    }

    fn get_scan_filter(&self) -> crate::commands::settings::ScanFolders {
        self.scan_folders.lock().ok().map(|f| f.clone()).unwrap_or_default()
    }

    pub fn has_data(&self) -> bool {
        self.db.count_items().unwrap_or(0) > 0
    }

    pub fn full_scan(&self) -> ScanResult {
        let has_data = self.has_data();
        if has_data {
            tracing::info!("DB has data, running incremental scan...");
            return self.incremental_scan();
        }
        tracing::info!("DB is empty, running full scan...");
        self.initial_full_scan()
    }

    pub fn resync(&self) -> ScanResult {
        tracing::info!("Full resync: clearing all data and re-scanning...");
        if let Err(e) = self.db.clear_all_items() {
            tracing::error!("Failed to clear all items: {}", e);
        }
        self.initial_full_scan()
    }

    fn initial_full_scan(&self) -> ScanResult {
        tracing::info!("Starting parallel scan (Start Menu + Desktop + Files)...");
        let filter = self.get_scan_filter();

        let result = std::thread::scope(|s| {
            let start_menu_handle = s.spawn(|| {
                tracing::info!("  [Scan] Start Menu Programs...");
                let shortcuts = start_menu::scan_start_menu();
                tracing::info!("  [Scan] Start Menu: {} items", shortcuts.len());
                shortcuts
            });

            let desktop_handle = s.spawn(|| {
                tracing::info!("  [Scan] Desktop shortcuts...");
                let shortcuts = start_menu::scan_desktop_shortcuts();
                tracing::info!("  [Scan] Desktop: {} items", shortcuts.len());
                shortcuts
            });

            let file_handle = s.spawn(|| {
                tracing::info!("  [Scan] User files...");
                let files = file_scanner::scan_all_user_dirs(Some(&filter));
                tracing::info!("  [Scan] Files: {} items", files.len());
                files
            });

            let start_menu_items = start_menu_handle.join().unwrap_or_default();
            let desktop_items = desktop_handle.join().unwrap_or_default();
            let file_items = file_handle.join().unwrap_or_default();

            let mut all_items = merge_deduped(start_menu_items, desktop_items);

            let existing_paths: std::collections::HashSet<String> =
                all_items.iter().map(|i| i.path.to_lowercase()).collect();

            for item in file_items {
                if !existing_paths.contains(&item.path.to_lowercase()) {
                    all_items.push(item);
                }
            }

            let result = ScanResult {
                start_menu_count: all_items.iter().filter(|i| i.source == "start_menu").count(),
                desktop_count: all_items.iter().filter(|i| i.source == "desktop").count(),
                file_count: all_items.iter().filter(|i| i.source == "file_scan").count(),
            };

            tracing::info!("Writing {} items to database...", result.total());
            if let Err(e) = self.db.upsert_items_batch(&all_items) {
                tracing::error!("Failed to write items to database: {}", e);
            } else {
                for item in &mut all_items {
                    if let Ok(Some(id)) = self.db.get_id_by_path(&item.path) {
                        item.id = Some(id);
                    }
                }
                tracing::info!("Successfully wrote {} items to database", result.total());
                self.index.reload(&self.db);
            }

            result
        });

        result
    }

    fn incremental_scan(&self) -> ScanResult {
        tracing::info!("Starting incremental scan...");
        let filter = self.get_scan_filter();

        let result = std::thread::scope(|s| {
            let start_menu_handle = s.spawn(|| {
                start_menu::scan_start_menu()
            });

            let desktop_handle = s.spawn(|| {
                start_menu::scan_desktop_shortcuts()
            });

            let file_handle = s.spawn(|| {
                file_scanner::scan_all_user_dirs(Some(&filter))
            });

            let start_menu_items = start_menu_handle.join().unwrap_or_default();
            let desktop_items = desktop_handle.join().unwrap_or_default();
            let file_items = file_handle.join().unwrap_or_default();

            let mut all_items = merge_deduped(start_menu_items, desktop_items);

            let existing_paths: std::collections::HashSet<String> =
                all_items.iter().map(|i| i.path.to_lowercase()).collect();

            for item in file_items {
                if !existing_paths.contains(&item.path.to_lowercase()) {
                    all_items.push(item);
                }
            }

            let result = ScanResult {
                start_menu_count: all_items.iter().filter(|i| i.source == "start_menu").count(),
                desktop_count: all_items.iter().filter(|i| i.source == "desktop").count(),
                file_count: all_items.iter().filter(|i| i.source == "file_scan").count(),
            };

            if let Err(e) = self.db.upsert_items_batch(&all_items) {
                tracing::error!("Incremental scan failed: {}", e);
            } else {
                for item in &mut all_items {
                    if let Ok(Some(id)) = self.db.get_id_by_path(&item.path) {
                        item.id = Some(id);
                    }
                }
                tracing::info!("Incremental scan: {} items updated", result.total());
                self.index.reload(&self.db);
            }

            result
        });

        result
    }

    pub fn handle_watch_event(&self, event: WatchEvent) {
        match event {
            WatchEvent::Created(info) => {
                if start_menu::should_skip_name_custom(&info.display_name) {
                    return;
                }
                let item = shortcut_to_item(info, ItemSource::StartMenu.as_str());
                if let Err(e) = self.db.upsert_item(&item) {
                    tracing::error!("Failed to insert new shortcut: {}", e);
                } else {
                    tracing::info!("Added new shortcut: {}", item.name);
                    self.index.upsert(&item);
                }
            }
            WatchEvent::Modified(info) => {
                if start_menu::should_skip_name_custom(&info.display_name) {
                    return;
                }
                let item = shortcut_to_item(info, ItemSource::StartMenu.as_str());
                if let Err(e) = self.db.upsert_item(&item) {
                    tracing::error!("Failed to update shortcut: {}", e);
                } else {
                    tracing::info!("Updated shortcut: {}", item.name);
                    self.index.upsert(&item);
                }
            }
            WatchEvent::Deleted(path) => {
                let path_str = path.to_string_lossy().to_string();
                if let Err(e) = self.db.delete_by_path(&path_str) {
                    tracing::error!("Failed to delete shortcut: {}", e);
                } else {
                    tracing::info!("Deleted shortcut: {}", path_str);
                    self.index.remove(&path_str);
                }
            }
        }
    }
}

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ScanResult {
    pub start_menu_count: usize,
    pub desktop_count: usize,
    pub file_count: usize,
}

impl ScanResult {
    pub fn total(&self) -> usize {
        self.start_menu_count + self.desktop_count + self.file_count
    }
}