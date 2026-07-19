use crate::db::Database;
use crate::db::models::PinnedCommand;
use std::sync::Arc;
use tauri::State;

/// 获取所有固定指令
#[tauri::command]
pub async fn get_pinned_commands(
    db: State<'_, Arc<Database>>,
) -> Result<Vec<PinnedCommand>, String> {
    db.get_pinned_commands().map_err(|e| e.to_string())
}

/// 固定指令
#[tauri::command]
pub async fn pin_command(
    item_id: Option<i64>,
    name: String,
    pinyin: String,
    acronym: String,
    path: String,
    icon_path: Option<String>,
    item_type: String,
    db: State<'_, Arc<Database>>,
) -> Result<i64, String> {
    db.pin_command(
        item_id,
        &name,
        &pinyin,
        &acronym,
        &path,
        icon_path.as_deref(),
        &item_type,
    ).map_err(|e| e.to_string())
}

/// 取消固定指令
#[tauri::command]
pub async fn unpin_command(
    id: i64,
    db: State<'_, Arc<Database>>,
) -> Result<bool, String> {
    db.unpin_command(id).map_err(|e| e.to_string())
}

/// 按路径取消固定
#[tauri::command]
pub async fn unpin_command_by_path(
    path: String,
    db: State<'_, Arc<Database>>,
) -> Result<bool, String> {
    db.unpin_command_by_path(&path).map_err(|e| e.to_string())
}

/// 更新固定指令排序
#[tauri::command]
pub async fn update_pinned_order(
    updates: Vec<(i64, i64)>,
    db: State<'_, Arc<Database>>,
) -> Result<(), String> {
    db.update_pinned_order(&updates).map_err(|e| e.to_string())
}
