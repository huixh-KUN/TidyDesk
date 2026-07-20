use tauri::State;
use std::sync::Arc;
use crate::plugin::{PluginInfo, PluginManager, PluginSearchResult};

/// 获取所有插件
#[tauri::command]
pub fn get_plugins(
    plugin_manager: State<'_, Arc<PluginManager>>,
) -> Result<Vec<PluginInfo>, String> {
    Ok(plugin_manager.get_plugins_info())
}

/// 搜索插件关键词
#[tauri::command]
pub fn search_plugins(
    query: String,
    plugin_manager: State<'_, Arc<PluginManager>>,
) -> Result<Vec<PluginSearchResult>, String> {
    Ok(plugin_manager.search_keywords(&query))
}

/// 获取插件目录路径
#[tauri::command]
pub fn get_plugin_dir(
    plugin_manager: State<'_, Arc<PluginManager>>,
) -> Result<String, String> {
    Ok(plugin_manager.get_plugin_dir().to_string_lossy().to_string())
}

/// 执行插件动作
#[tauri::command]
pub fn execute_plugin_action(
    action_type: String,
    action_data: serde_json::Value,
    search_query: Option<String>,
) -> Result<(), String> {
    let query = search_query.unwrap_or_default();
    
    // 构建 PluginAction
    let action = match action_type.as_str() {
        "open_url" => {
            let url = action_data.get("url")
                .and_then(|u| u.as_str())
                .ok_or("Missing url field")?
                .to_string();
            crate::plugin::PluginAction::OpenUrl { url }
        }
        "open_path" => {
            let path = action_data.get("path")
                .and_then(|p| p.as_str())
                .ok_or("Missing path field")?
                .to_string();
            crate::plugin::PluginAction::OpenPath { path }
        }
        "run_command" => {
            let command = action_data.get("command")
                .and_then(|c| c.as_str())
                .ok_or("Missing command field")?
                .to_string();
            let args = action_data.get("args")
                .and_then(|a| a.as_array())
                .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                .unwrap_or_default();
            crate::plugin::PluginAction::RunCommand { command, args }
        }
        "copy_text" => {
            let text = action_data.get("text")
                .and_then(|t| t.as_str())
                .ok_or("Missing text field")?
                .to_string();
            crate::plugin::PluginAction::CopyText { text }
        }
        "trash_item" => {
            let path = action_data.get("path")
                .and_then(|p| p.as_str())
                .ok_or("Missing path field")?
                .to_string();
            crate::plugin::PluginAction::TrashItem { path }
        }
        "show_in_folder" => {
            let path = action_data.get("path")
                .and_then(|p| p.as_str())
                .ok_or("Missing path field")?
                .to_string();
            crate::plugin::PluginAction::ShowInFolder { path }
        }
        "copy_file" => {
            let file_path = action_data.get("file_path")
                .and_then(|f| f.as_str())
                .ok_or("Missing file_path field")?
                .to_string();
            crate::plugin::PluginAction::CopyFile { file_path }
        }
        "copy_image" => {
            let image_data = action_data.get("image_data")
                .and_then(|i| i.as_str())
                .ok_or("Missing image_data field")?
                .to_string();
            crate::plugin::PluginAction::CopyImage { image_data }
        }
        "paste_text" => {
            let text = action_data.get("text")
                .and_then(|t| t.as_str())
                .ok_or("Missing text field")?
                .to_string();
            crate::plugin::PluginAction::PasteText { text }
        }
        "type_string" => {
            let text = action_data.get("text")
                .and_then(|t| t.as_str())
                .ok_or("Missing text field")?
                .to_string();
            crate::plugin::PluginAction::TypeString { text }
        }
        "get_user_info" => {
            crate::plugin::PluginAction::GetUserInfo
        }
        "get_app_version" => {
            crate::plugin::PluginAction::GetAppVersion
        }
        "capture_screen" => {
            crate::plugin::PluginAction::CaptureScreen
        }
        _ => {
            return Err(format!("Unknown action type: {}", action_type));
        }
    };
    
    // 创建临时 PluginManager 来执行动作
    let manager = PluginManager::new();
    manager.execute_action(&action, &query)
}

/// 获取插件 HTML 内容
#[tauri::command]
pub fn get_plugin_html(
    plugin_id: String,
    main_file: String,
    plugin_manager: State<'_, Arc<PluginManager>>,
) -> Result<String, String> {
    plugin_manager.read_plugin_html(&plugin_id, &main_file)
}

/// 获取插件文件路径（用于资源加载）
#[tauri::command]
pub fn get_plugin_path(
    plugin_id: String,
    plugin_manager: State<'_, Arc<PluginManager>>,
) -> Result<String, String> {
    let path = plugin_manager.get_plugin_resource_path(&plugin_id);
    Ok(path.to_string_lossy().to_string())
}

/// 复制文件到剪贴板
#[tauri::command]
pub async fn copy_file_to_clipboard(file_path: String) -> Result<(), String> {
    // 实现复制文件到剪贴板
    Ok(())
}

/// 复制图片到剪贴板
#[tauri::command]
pub async fn copy_image_to_clipboard(image_data: String) -> Result<(), String> {
    // 实现复制图片到剪贴板
    Ok(())
}

/// 粘贴文本到当前活动窗口
#[tauri::command]
pub async fn paste_text_to_active_window(text: String) -> Result<(), String> {
    // 实现粘贴文本到当前活动窗口
    Ok(())
}

/// 输入字符串到当前活动窗口
#[tauri::command]
pub async fn type_string_to_active_window(text: String) -> Result<(), String> {
    // 实现输入字符串到当前活动窗口
    Ok(())
}

/// 获取用户信息
#[tauri::command]
pub async fn get_user_info() -> Result<serde_json::Value, String> {
    // 实现获取用户信息
    Ok(serde_json::json!({
        "id": "local_user",
        "name": "Local User",
        "avatar": null
    }))
}

/// 获取应用版本
#[tauri::command]
pub async fn get_app_version() -> Result<String, String> {
    Ok(env!("CARGO_PKG_VERSION").to_string())
}

/// 获取平台信息
#[tauri::command]
pub async fn get_platform() -> Result<String, String> {
    Ok(std::env::consts::OS.to_string())
}

/// 屏幕截图
#[tauri::command]
pub async fn capture_screen() -> Result<String, String> {
    // 实现屏幕截图
    Ok("".to_string())
}

/// 显示通知
#[tauri::command]
pub async fn show_notification(title: String, body: String, icon: Option<String>) -> Result<(), String> {
    // 实现显示通知
    Ok(())
}

/// 插件存储操作
#[tauri::command]
pub async fn plugin_storage_get(
    plugin_id: String,
    key: String,
) -> Result<serde_json::Value, String> {
    // 实现插件存储获取
    Ok(serde_json::Value::Null)
}

#[tauri::command]
pub async fn plugin_storage_set(
    plugin_id: String,
    key: String,
    value: serde_json::Value,
) -> Result<(), String> {
    // 实现插件存储设置
    Ok(())
}

#[tauri::command]
pub async fn plugin_storage_remove(
    plugin_id: String,
    key: String,
) -> Result<(), String> {
    // 实现插件存储删除
    Ok(())
}

/// 插件数据库操作
#[tauri::command]
pub async fn plugin_db_get(
    plugin_id: String,
    key: String,
) -> Result<serde_json::Value, String> {
    // 实现插件数据库获取
    Ok(serde_json::Value::Null)
}

#[tauri::command]
pub async fn plugin_db_put(
    plugin_id: String,
    key: String,
    value: serde_json::Value,
) -> Result<(), String> {
    // 实现插件数据库设置
    Ok(())
}

#[tauri::command]
pub async fn plugin_db_remove(
    plugin_id: String,
    key: String,
) -> Result<(), String> {
    // 实现插件数据库删除
    Ok(())
}

/// 写入插件 HTML 到临时文件，返回文件路径
#[tauri::command]
pub async fn write_plugin_temp_file(
    plugin_id: String,
    html: String,
    app: tauri::AppHandle,
) -> Result<String, String> {
    use tauri::Manager;
    let temp_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?
        .join("plugin_temp");

    std::fs::create_dir_all(&temp_dir)
        .map_err(|e| format!("Failed to create temp dir: {}", e))?;

    let filename = format!("{}_{}.html", plugin_id, chrono::Utc::now().timestamp_millis());
    let file_path = temp_dir.join(&filename);

    std::fs::write(&file_path, html)
        .map_err(|e| format!("Failed to write temp file: {}", e))?;

    Ok(file_path.to_string_lossy().to_string())
}
