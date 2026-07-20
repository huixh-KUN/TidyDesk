mod clipboard;
mod commands;
mod db;
mod plugin;
mod scanner;
mod search;
mod shell;

use clipboard::ClipboardManager;
use db::Database;
use plugin::PluginManager;
use scanner::ScanManager;
use search::SearchEngine;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, State,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Serialize, Deserialize, Default, Clone, Copy)]
struct WindowPosition {
    x: i32,
    y: i32,
}

/// 解析并注册快捷键
fn register_shortcut(app: &tauri::AppHandle, shortcut_str: &str) -> Result<(), String> {
    // 先卸载所有已有快捷键
    app.global_shortcut().unregister_all().map_err(|e| e.to_string())?;

    // 解析新快捷键
    let (modifiers, code) = commands::settings::parse_shortcut(shortcut_str)
        .ok_or_else(|| format!("Invalid shortcut: {}", shortcut_str))?;
    let shortcut = Shortcut::new(Some(modifiers), code);

    // 注册并绑定 handler
    app.global_shortcut()
        .on_shortcut(shortcut, |app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                toggle_window(app);
            }
        })
        .map_err(|e| e.to_string())?;

    tracing::info!("Global shortcut changed to: {}", shortcut_str);
    Ok(())
}

#[tauri::command]
fn change_shortcut(shortcut: String, app: tauri::AppHandle) -> Result<String, String> {
    register_shortcut(&app, &shortcut)?;
    Ok(shortcut)
}

fn position_path(app: &tauri::AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .expect("Failed to get app data dir")
        .join("window_position.json")
}

fn save_window_position(app: &tauri::AppHandle, x: i32, y: i32) {
    let pos = WindowPosition { x, y };
    if let Ok(json) = serde_json::to_string(&pos) {
        let _ = std::fs::write(position_path(app), json);
    }
}

fn load_window_position(app: &tauri::AppHandle) -> Option<WindowPosition> {
    let data = std::fs::read_to_string(position_path(app)).ok()?;
    serde_json::from_str(&data).ok()
}

struct DragState {
    is_dragging: AtomicBool,
}

impl DragState {
    fn new() -> Self {
        Self { is_dragging: AtomicBool::new(false) }
    }
}

#[tauri::command]
fn set_dragging(state: bool, drag_state: State<'_, DragState>) {
    drag_state.is_dragging.store(state, Ordering::SeqCst);
}

/// 录制快捷键前先卸载所有全局快捷键，避免系统拦截按键
#[tauri::command]
fn unregister_all_shortcuts(app: tauri::AppHandle) -> Result<(), String> {
    app.global_shortcut().unregister_all().map_err(|e| e.to_string())
}

fn toggle_window(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let visible = win.is_visible().unwrap_or(false);
        let focused = win.is_focused().unwrap_or(false);
        if visible && focused {
            let _ = win.hide();
        } else {
            // 恢复上次保存的位置，首次启动则居中
            if let Some(pos) = load_window_position(app) {
                let _ = win.set_position(tauri::Position::Physical(
                    tauri::PhysicalPosition::new(pos.x, pos.y),
                ));
            } else {
                let _ = win.center();
            }
            let _ = win.show();
            let _ = win.unminimize();
            let _ = win.set_focus();
            // 通知前端聚焦输入框并清空
            let _ = app.emit("tidydesk://show", ());
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    // 默认快捷键（启动时会被 settings 覆盖）
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |_app, _shortcut, _event| {
                    // handler is registered dynamically via on_shortcut
                })
                .build(),
        )
        .setup(move |app| {
            let app_dir = app.path().app_data_dir().expect("Failed to get app data dir");
            std::fs::create_dir_all(&app_dir).expect("Failed to create app data dir");

            let db_path = app_dir.join("tidydesk.db");
            tracing::info!("Database path: {:?}", db_path);

            let database = Arc::new(
                Database::new(db_path).expect("Failed to initialize database"),
            );

            let search_engine = Arc::new(SearchEngine::new(database.clone()));
            let scan_manager = Arc::new(ScanManager::new(database.clone(), search_engine.index().clone()));

            // ---------------- 加载设置并注册快捷键 ----------------
            let settings = commands::settings::load_settings(app.handle().clone());
            let shortcut_str = settings.shortcut.clone();
            match register_shortcut(app.handle(), &shortcut_str) {
                Ok(()) => tracing::info!("Global shortcut registered: {}", shortcut_str),
                Err(e) => {
                    tracing::warn!("Failed to register '{}', falling back to Ctrl+Space: {}", shortcut_str, e);
                    let _ = register_shortcut(app.handle(), "Ctrl+Space");
                }
            }

            // ---------------- 系统托盘 ----------------
            let show_item = MenuItem::with_id(app, "show", "显示搜索窗口", true, None::<&str>)?;
            let hide_item = MenuItem::with_id(app, "hide", "隐藏窗口", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出 TidyDesk", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&show_item, &hide_item, &quit_item])?;

            let _tray = TrayIconBuilder::with_id("main-tray")
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("TidyDesk - 按 Ctrl+Space 快速呼出")
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => toggle_window(app),
                    "hide" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.hide();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_window(tray.app_handle());
                    }
                })
                .build(app)?;

            // ---------------- 文件监控 ----------------
            let watcher = scanner::watcher::StartMenuWatcher::start();
            let watcher_scan_manager = scan_manager.clone();
            std::thread::spawn(move || loop {
                match watcher.receiver.recv() {
                    Ok(event) => watcher_scan_manager.handle_watch_event(event),
                    Err(e) => {
                        tracing::error!("Watcher channel error: {}", e);
                        break;
                    }
                }
            });

            // 初始化插件管理器
            let mut plugin_mgr = PluginManager::new();
            let _ = plugin_mgr.load_plugins();
            let plugin_manager = Arc::new(plugin_mgr);

            app.manage(database);
            app.manage(search_engine);
            app.manage(scan_manager.clone());
            app.manage(plugin_manager);
            app.manage(commands::icon::IconCache::default());
            app.manage(DragState::new());

            // 启动剪贴板监听
            let clipboard_db_path = app.path().app_data_dir().expect("Failed to get app data dir").join("tidydesk.db");
            let clipboard_conn = std::sync::Arc::new(std::sync::Mutex::new(
                rusqlite::Connection::open(&clipboard_db_path).expect("Failed to open database for clipboard")
            ));
            let clipboard_manager = std::sync::Arc::new(ClipboardManager::new(clipboard_conn));
            ClipboardManager::start_monitoring(app.handle().clone());
            app.manage(clipboard_manager);

            std::thread::spawn(move || {
                tracing::info!("Starting initial full scan...");
                let result = scan_manager.full_scan();
                tracing::info!("Initial scan complete: {} items", result.total());
            });

            // 启动时先隐藏，让用户用快捷键唤出（uTools 风格）
            // 同时显式关闭系统窗口阴影，避免 Windows DWM 画出矩形阴影框
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.set_shadow(false);
                let _ = win.hide();
            }

            Ok(())
        })
        .on_window_event(move |window, event| {
            // 窗口移动时保存位置
            if let tauri::WindowEvent::Moved(pos) = event {
                save_window_position(window.app_handle(), pos.x, pos.y);
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
            // 失焦自动隐藏（像 uTools），拖动期间不隐藏
            if let tauri::WindowEvent::Focused(false) = event {
                let dragging = window.app_handle().state::<DragState>();
                if !dragging.is_dragging.load(Ordering::SeqCst) {
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::search::search_items,
            commands::search::get_recent_apps,
            commands::scan::full_scan,
            commands::scan::resync_all,
            commands::refresh::refresh,
            commands::launch::launch_item,
            commands::icon::get_icon,
            commands::settings::load_settings,
            commands::settings::save_settings,
            commands::settings::set_autostart,
            commands::settings::get_autostart,
            change_shortcut,
            unregister_all_shortcuts,
            set_dragging,
            commands::system::run_system_command,
            commands::system::open_url,
            commands::system::open_folder,
            commands::system::open_in_terminal,
            commands::refresh::clear_history,
            commands::clipboard::clipboard_get_history,
            commands::clipboard::clipboard_search,
            commands::clipboard::clipboard_delete,
            commands::clipboard::clipboard_clear,
            commands::clipboard::clipboard_get_stats,
            commands::clipboard::clipboard_write_text,
            commands::pinned::get_pinned_commands,
            commands::pinned::pin_command,
            commands::pinned::unpin_command,
            commands::pinned::unpin_command_by_path,
            commands::pinned::update_pinned_order,
            commands::shortcuts::get_local_shortcuts,
            commands::shortcuts::add_local_shortcut,
            commands::shortcuts::delete_local_shortcut,
            commands::shortcuts::update_local_shortcut_alias,
            commands::plugin::get_plugins,
            commands::plugin::search_plugins,
            commands::plugin::get_plugin_dir,
            commands::plugin::execute_plugin_action,
            commands::plugin::get_plugin_html,
            commands::plugin::get_plugin_path,
            commands::plugin::copy_file_to_clipboard,
            commands::plugin::copy_image_to_clipboard,
            commands::plugin::paste_text_to_active_window,
            commands::plugin::type_string_to_active_window,
            commands::plugin::get_user_info,
            commands::plugin::get_app_version,
            commands::plugin::get_platform,
            commands::plugin::capture_screen,
            commands::plugin::show_notification,
            commands::plugin::plugin_storage_get,
            commands::plugin::plugin_storage_set,
            commands::plugin::plugin_storage_remove,
            commands::plugin::plugin_db_get,
            commands::plugin::plugin_db_put,
            commands::plugin::plugin_db_remove,
            commands::plugin::write_plugin_temp_file,
            // 超级命令
            commands::command::cmd_find,
            commands::command::cmd_jump,
            commands::command::cmd_run,
            commands::command::cmd_env,
            commands::command::cmd_ip,
            commands::command::cmd_uuid,
            commands::command::cmd_ts,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
