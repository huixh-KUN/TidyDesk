use crate::db::Database;
use crate::db::models::LocalShortcut;
use crate::scanner::to_pinyin;
use std::sync::Arc;
use tauri::State;

/// 获取所有本地快捷方式
#[tauri::command]
pub async fn get_local_shortcuts(
    db: State<'_, Arc<Database>>,
) -> Result<Vec<LocalShortcut>, String> {
    db.get_local_shortcuts().map_err(|e| e.to_string())
}

/// 添加本地快捷方式（通过路径）
#[tauri::command]
pub async fn add_local_shortcut(
    name: String,
    path: String,
    shortcut_type: String,
    db: State<'_, Arc<Database>>,
) -> Result<i64, String> {
    let (pinyin, acronym) = to_pinyin(&name);
    db.add_local_shortcut(
        &name,
        None,
        &path,
        &shortcut_type,
        None,
        &pinyin,
        &acronym,
    ).map_err(|e| e.to_string())
}

/// 删除本地快捷方式
#[tauri::command]
pub async fn delete_local_shortcut(
    id: i64,
    db: State<'_, Arc<Database>>,
) -> Result<bool, String> {
    db.delete_local_shortcut(id).map_err(|e| e.to_string())
}

/// 更新本地快捷方式别名
#[tauri::command]
pub async fn update_local_shortcut_alias(
    id: i64,
    alias: String,
    db: State<'_, Arc<Database>>,
) -> Result<bool, String> {
    let (pinyin, acronym) = to_pinyin(&alias);
    db.update_local_shortcut_alias(id, &alias, &pinyin, &acronym).map_err(|e| e.to_string())
}
