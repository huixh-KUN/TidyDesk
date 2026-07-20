use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub success: bool,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

/// find 命令 - 文件搜索
#[tauri::command]
pub fn cmd_find(pattern: String, search_path: Option<String>) -> Result<Vec<serde_json::Value>, String> {
    let base_path = search_path
        .map(PathBuf::from)
        .unwrap_or_else(|| dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")));
    
    let mut results = Vec::new();
    let max_results = 50;
    
    // 简单的通配符匹配
    let pattern_lower = pattern.to_lowercase();
    
    for entry in walkdir::WalkDir::new(&base_path)
        .max_depth(5)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy().to_lowercase();
            // 跳过隐藏目录和系统目录
            !name.starts_with('.') && 
            !["node_modules", "target", ".git", "__pycache__", "venv"].contains(&name.as_str())
        })
    {
        if results.len() >= max_results {
            break;
        }
        
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path().to_string_lossy().to_string();
        
        // 匹配文件名
        let matched = if pattern_lower.contains('*') {
            // 通配符匹配
            let parts: Vec<&str> = pattern_lower.split('*').collect();
            if parts.len() == 2 {
                let prefix = parts[0];
                let suffix = parts[1];
                name.to_lowercase().starts_with(prefix) && name.to_lowercase().ends_with(suffix)
            } else {
                name.to_lowercase().contains(&pattern_lower.replace('*', ""))
            }
        } else {
            // 模糊匹配
            name.to_lowercase().contains(&pattern_lower)
        };
        
        if matched {
            results.push(serde_json::json!({
                "name": name,
                "path": path,
                "is_dir": entry.path().is_dir(),
            }));
        }
    }
    
    Ok(results)
}

/// jump 命令 - 打开目录
#[tauri::command]
pub fn cmd_jump(path: String) -> Result<CommandResult, String> {
    let target = if path.starts_with("~") {
        // 支持 ~ 作为 home 目录
        dirs::home_dir()
            .map(|h| h.join(path.trim_start_matches("~/").trim_start_matches("~")))
            .ok_or("无法获取用户目录")?
    } else if path.len() == 1 || (path.len() == 2 && path.ends_with(':')) {
        // 支持盘符如 D: 或 D
        PathBuf::from(format!("{}:\\", path.trim_end_matches(':')))
    } else {
        PathBuf::from(&path)
    };
    
    if !target.exists() {
        return Ok(CommandResult {
            success: false,
            message: format!("目录不存在: {}", target.display()),
            data: None,
        });
    }
    
    // 打开目录
    crate::shell::shell_open(&target.to_string_lossy())
        .map_err(|e| format!("打开目录失败: {}", e))?;
    
    Ok(CommandResult {
        success: true,
        message: format!("已打开: {}", target.display()),
        data: Some(serde_json::json!({
            "path": target.to_string_lossy().to_string()
        })),
    })
}

/// cmd 命令 - 运行命令行
#[tauri::command]
pub fn cmd_run(command: String) -> Result<CommandResult, String> {
    let output = std::process::Command::new("cmd")
        .args(["/C", &command])
        .output()
        .map_err(|e| format!("执行命令失败: {}", e))?;
    
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    
    if output.status.success() {
        Ok(CommandResult {
            success: true,
            message: if stdout.is_empty() { "命令执行成功".to_string() } else { stdout },
            data: None,
        })
    } else {
        Ok(CommandResult {
            success: false,
            message: if stderr.is_empty() { "命令执行失败".to_string() } else { stderr },
            data: None,
        })
    }
}

/// env 命令 - 查看环境变量
#[tauri::command]
pub fn cmd_env(var_name: String) -> Result<CommandResult, String> {
    match std::env::var(&var_name) {
        Ok(value) => Ok(CommandResult {
            success: true,
            message: value.clone(),
            data: Some(serde_json::json!({
                "name": var_name,
                "value": value
            })),
        }),
        Err(_) => Ok(CommandResult {
            success: false,
            message: format!("环境变量 {} 不存在", var_name),
            data: None,
        }),
    }
}

/// ip 命令 - 查看IP地址
#[tauri::command]
pub fn cmd_ip() -> Result<CommandResult, String> {
    let output = std::process::Command::new("ipconfig")
        .output()
        .map_err(|e| format!("获取IP失败: {}", e))?;
    
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    
    // 提取 IPv4 地址
    let ips: Vec<&str> = stdout.lines()
        .filter(|line| line.contains("IPv4"))
        .filter_map(|line| line.split(':').nth(1))
        .map(|s| s.trim())
        .collect();
    
    Ok(CommandResult {
        success: true,
        message: ips.join(", "),
        data: Some(serde_json::json!({
            "ips": ips
        })),
    })
}

/// uuid 命令 - 生成UUID
#[tauri::command]
pub fn cmd_uuid() -> Result<CommandResult, String> {
    let id = uuid::Uuid::new_v4().to_string();
    Ok(CommandResult {
        success: true,
        message: id.clone(),
        data: Some(serde_json::json!({
            "uuid": id
        })),
    })
}

/// ts 命令 - 时间戳转换
#[tauri::command]
pub fn cmd_ts(timestamp: Option<String>) -> Result<CommandResult, String> {
    use chrono::{DateTime, Utc, TimeZone};
    
    match timestamp {
        Some(ts_str) => {
            // 解析时间戳
            let ts: i64 = ts_str.parse().map_err(|_| "无效的时间戳".to_string())?;
            
            // 判断是秒还是毫秒
            let dt = if ts > 1_000_000_000_000 {
                // 毫秒
                DateTime::from_timestamp_millis(ts)
            } else {
                // 秒
                DateTime::from_timestamp(ts, 0)
            };
            
            match dt {
                Some(dt) => Ok(CommandResult {
                    success: true,
                    message: dt.format("%Y-%m-%d %H:%M:%S").to_string(),
                    data: Some(serde_json::json!({
                        "timestamp": ts,
                        "datetime": dt.format("%Y-%m-%d %H:%M:%S").to_string(),
                        "utc": dt.to_rfc3339()
                    })),
                }),
                None => Ok(CommandResult {
                    success: false,
                    message: "无效的时间戳".to_string(),
                    data: None,
                }),
            }
        }
        None => {
            // 返回当前时间戳
            let now = Utc::now();
            Ok(CommandResult {
                success: true,
                message: format!("{} ({})", now.timestamp(), now.format("%Y-%m-%d %H:%M:%S")),
                data: Some(serde_json::json!({
                    "timestamp": now.timestamp(),
                    "datetime": now.format("%Y-%m-%d %H:%M:%S").to_string()
                })),
            })
        }
    }
}