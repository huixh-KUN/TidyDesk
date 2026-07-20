use crate::commands::settings::load_settings;
use crate::scanner::ScanManager;
use std::sync::Arc;

/// 全量扫描（增量模式：有数据时只更新变化）
#[tauri::command]
pub fn full_scan(scan_manager: tauri::State<'_, Arc<ScanManager>>, app: tauri::AppHandle) -> String {
    tracing::info!("Starting full scan...");
    let settings = load_settings(app);
    scan_manager.set_scan_folders(settings.scan_folders);
    let result = scan_manager.full_scan();
    let msg = format!("Scan complete: {} items total", result.total());
    tracing::info!("{}", msg);
    msg
}

/// 重新同步：清空全部数据 + 重新全量扫描
#[tauri::command]
pub fn resync_all(scan_manager: tauri::State<'_, Arc<ScanManager>>, app: tauri::AppHandle) -> String {
    tracing::info!("Starting resync...");
    let settings = load_settings(app);
    scan_manager.set_scan_folders(settings.scan_folders);
    let result = scan_manager.resync();
    let msg = format!("Resync complete: {} items re-indexed", result.total());
    tracing::info!("{}", msg);
    msg
}