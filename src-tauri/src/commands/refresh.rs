use crate::scanner::ScanManager;
use std::sync::Arc;

/// 手动刷新：触发全量重扫
#[tauri::command]
pub fn refresh(scan_manager: tauri::State<'_, Arc<ScanManager>>) -> String {
    tracing::info!("Manual refresh triggered...");
    let result = scan_manager.full_scan();
    format!("Refresh complete: {} items updated", result.total())
}

/// 清除所有使用记录（frequency=0, last_launched=NULL）
#[tauri::command]
pub fn clear_history(scan_manager: tauri::State<'_, Arc<ScanManager>>) -> Result<String, String> {
    match scan_manager.db.clear_launch_history() {
        Ok(n) => {
            scan_manager.index.reload(&scan_manager.db);
            Ok(format!("已清除 {} 条使用记录", n))
        }
        Err(e) => Err(format!("清除失败: {}", e)),
    }
}
