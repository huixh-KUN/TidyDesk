use crate::clipboard::{ClipboardManager, models::*};
use std::sync::Arc;
use tauri::State;

/// 获取剪贴板历史
#[tauri::command]
pub async fn clipboard_get_history(
    page: usize,
    page_size: usize,
    filter: Option<String>,
    manager: State<'_, Arc<ClipboardManager>>,
) -> Result<(Vec<ClipboardItem>, i64), String> {
    manager
        .get_history(page, page_size, filter.as_deref())
        .map_err(|e| e.to_string())
}

/// 搜索剪贴板
#[tauri::command]
pub async fn clipboard_search(
    keyword: String,
    manager: State<'_, Arc<ClipboardManager>>,
) -> Result<Vec<ClipboardItem>, String> {
    manager.search(&keyword).map_err(|e| e.to_string())
}

/// 删除剪贴板条目
#[tauri::command]
pub async fn clipboard_delete(
    id: String,
    manager: State<'_, Arc<ClipboardManager>>,
) -> Result<bool, String> {
    manager.delete_item(&id).map_err(|e| e.to_string())
}

/// 清空剪贴板历史
#[tauri::command]
pub async fn clipboard_clear(
    content_type: Option<String>,
    manager: State<'_, Arc<ClipboardManager>>,
) -> Result<i64, String> {
    manager
        .clear(content_type.as_deref())
        .map_err(|e| e.to_string())
}

/// 获取剪贴板统计
#[tauri::command]
pub async fn clipboard_get_stats(
    manager: State<'_, Arc<ClipboardManager>>,
) -> Result<ClipboardStats, String> {
    manager.get_stats().map_err(|e| e.to_string())
}

/// 写入文本到剪贴板
#[tauri::command]
pub async fn clipboard_write_text(
    text: String,
    manager: State<'_, Arc<ClipboardManager>>,
) -> Result<bool, String> {
    Ok(manager.write_text(&text))
}
