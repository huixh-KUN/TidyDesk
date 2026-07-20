use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::db::models::{Item, ItemType};
use crate::scanner::to_pinyin;

const SKIP_DIRS: &[&str] = &[
    "node_modules", ".git", ".svn", ".hg",
    "__pycache__", ".venv", "venv", ".env",
    "target", "build", "dist", ".next",
    "AppData", ".cache", ".npm", ".yarn",
    "$Recycle.Bin", "System Volume Information",
];

const SKIP_EXTS: &[&str] = &[
    "tmp", "temp", "bak", "swp", "swo",
    "lnk", "url", "ini", "thumbs.db", "desktop.ini",
];

const MAX_DEPTH: usize = 6;
const MAX_FILES: usize = 5000;

pub fn get_user_dirs(scan_filter: Option<&crate::commands::settings::ScanFolders>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    if let Some(home) = dirs::home_dir() {
        let desktop = home.join("Desktop");
        if desktop.exists() && desktop.is_dir() {
            dirs.push(desktop);
        }

        let filterable: [(&str, bool); 5] = [
            ("Documents", scan_filter.map_or(true, |f| f.documents)),
            ("Downloads", scan_filter.map_or(true, |f| f.downloads)),
            ("Pictures", scan_filter.map_or(true, |f| f.pictures)),
            ("Videos", scan_filter.map_or(true, |f| f.videos)),
            ("Music", scan_filter.map_or(true, |f| f.music)),
        ];

        for (name, enabled) in &filterable {
            if *enabled {
                let path = home.join(name);
                if path.exists() && path.is_dir() {
                    dirs.push(path);
                }
            }
        }
    }

    dirs
}

fn should_skip_dir(name: &str) -> bool {
    let lower = name.to_lowercase();
    SKIP_DIRS.iter().any(|s| lower == s.to_lowercase())
}

fn should_skip_file(name: &str) -> bool {
    let lower = name.to_lowercase();

    if lower.starts_with('.') {
        return true;
    }

    if let Some(ext) = Path::new(name).extension() {
        let ext_str = ext.to_string_lossy().to_lowercase();
        if SKIP_EXTS.contains(&ext_str.as_str()) {
            return true;
        }
    }

    false
}

fn get_item_type(path: &Path) -> ItemType {
    if path.is_dir() {
        ItemType::Directory
    } else {
        ItemType::File
    }
}

fn scan_dir(dir: &Path) -> Vec<Item> {
    let mut items = Vec::new();
    let now = chrono::Utc::now().to_rfc3339();

    for entry in WalkDir::new(dir)
        .max_depth(MAX_DEPTH)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            !should_skip_dir(&name)
        })
    {
        if items.len() >= MAX_FILES {
            break;
        }

        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };

        let name = entry.file_name().to_string_lossy().to_string();

        if should_skip_file(&name) {
            continue;
        }

        let path = entry.path();
        let (pinyin, acronym) = to_pinyin(&name);
        let item_type = get_item_type(path);
        let icon_path = None;

        items.push(Item {
            id: None,
            name,
            pinyin,
            acronym,
            path: path.to_string_lossy().to_string(),
            icon_path,
            item_type: item_type.as_str().to_string(),
            source: "file_scan".to_string(),
            frequency: 0,
            last_launched: None,
            created_at: now.clone(),
            updated_at: now.clone(),
        });
    }

    items
}

pub fn scan_all_user_dirs(scan_filter: Option<&crate::commands::settings::ScanFolders>) -> Vec<Item> {
    let dirs = get_user_dirs(scan_filter);
    let mut all_items = Vec::new();

    for dir in &dirs {
        tracing::info!("Scanning directory: {:?}", dir);
        let items = scan_dir(dir);
        tracing::info!("  Found {} items", items.len());
        all_items.extend(items);
    }

    tracing::info!("Total files found: {}", all_items.len());
    all_items
}