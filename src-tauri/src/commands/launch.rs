use crate::db::Database;
use crate::search::SearchEngine;
use std::sync::Arc;

/// 解码 base64 路径（前端为避免 IPC 中文乱码而编码）
fn decode_path(encoded: &str) -> String {
    use base64::Engine;
    if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(encoded) {
        if let Ok(s) = String::from_utf8(bytes) {
            return s;
        }
    }
    encoded.to_string()
}

/// 启动命令：打开指定路径的应用/文件，并更新使用频率
#[tauri::command]
pub fn launch_item(
    db: tauri::State<'_, Arc<Database>>,
    search_engine: tauri::State<'_, Arc<SearchEngine>>,
    id: i64,
    path: String,
) -> String {
    let real_path = decode_path(&path);
    tracing::info!("Launching item: id={}, path={}", id, real_path);

    // 先用 id 尝试
    let mut recorded = false;
    if id > 0 {
        if db.record_launch(id).is_ok() {
            recorded = true;
        }
    }
    // id 无效或更新失败，用 path 兜底
    if !recorded {
        if db.record_launch_by_path(&real_path).is_ok() {
            recorded = true;
        } else {
            if let Ok(Some(real_id)) = db.get_id_by_path(&real_path) {
                let _ = db.record_launch(real_id);
            }
        }
    }
    if !recorded {
        tracing::warn!("Failed to record launch for path={}", real_path);
    }

    // 同步更新内存索引（避免重启才能看到历史）
    search_engine.index().record_launch(&real_path);

    // 使用 ShellExecute 打开
    match crate::shell::shell_open(&real_path) {
        Ok(_) => format!("Launched: {}", real_path),
        Err(e) => {
            tracing::error!("Failed to launch {}: {}", real_path, e);
            format!("Failed to launch: {}", e)
        }
    }
}
