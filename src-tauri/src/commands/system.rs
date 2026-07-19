use std::process::Command;

#[tauri::command]
pub fn run_system_command(command: String) -> Result<String, String> {
    match command.as_str() {
        "shutdown" => {
            Command::new("shutdown")
                .args(["/s", "/t", "3"])
                .spawn()
                .map_err(|e| format!("关机失败: {}", e))?;
            Ok("正在关机...".to_string())
        }
        "reboot" => {
            Command::new("shutdown")
                .args(["/r", "/t", "3"])
                .spawn()
                .map_err(|e| format!("重启失败: {}", e))?;
            Ok("正在重启...".to_string())
        }
        "lock" => {
            Command::new("rundll32.exe")
                .args(["user32.dll,LockWorkStation"])
                .spawn()
                .map_err(|e| format!("锁屏失败: {}", e))?;
            Ok("已锁屏".to_string())
        }
        "hibernate" => {
            Command::new("shutdown")
                .args(["/h"])
                .spawn()
                .map_err(|e| format!("休眠失败: {}", e))?;
            Ok("正在休眠...".to_string())
        }
        "sleep" => {
            Command::new("rundll32.exe")
                .args(["powrprof.dll,SetSuspendState", "0", "1", "0"])
                .spawn()
                .map_err(|e| format!("睡眠失败: {}", e))?;
            Ok("已进入睡眠".to_string())
        }
        "logout" => {
            Command::new("shutdown")
                .args(["/l"])
                .spawn()
                .map_err(|e| format!("注销失败: {}", e))?;
            Ok("正在注销...".to_string())
        }
        "terminal" => {
            // 打开当前用户目录的终端
            let home = dirs::home_dir().unwrap_or_default();
            if Command::new("wt.exe").args(["-d", home.to_str().unwrap_or(".")]).spawn().is_ok() {
                return Ok("已打开终端".to_string());
            }
            Command::new("powershell.exe")
                .args(["-NoExit"])
                .spawn()
                .map(|_| "已打开终端".to_string())
                .map_err(|e| format!("打开终端失败: {}", e))
        }
        "folder" => {
            // 打开用户主目录
            let home = dirs::home_dir().unwrap_or_default();
            crate::shell::shell_open(&home.to_string_lossy()).map_err(|e| format!("打开文件夹失败: {}", e))?;
            Ok("已打开文件夹".to_string())
        }
        _ => Err(format!("未知命令: {}", command)),
    }
}

/// 打开 URL（用系统默认浏览器）
#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    let mut u = url.trim().to_string();
    if u.is_empty() {
        return Err("URL 为空".to_string());
    }
    if !u.starts_with("http://") && !u.starts_with("https://") && !u.starts_with("file://") {
        u = format!("https://{}", u);
    }
    crate::shell::shell_open(&u).map_err(|e| format!("打开 URL 失败: {}", e))
}

/// 用资源管理器打开文件夹或文件所在目录
#[tauri::command]
pub fn open_folder(path: String) -> Result<(), String> {
    let p = path.trim();
    if p.is_empty() {
        return Err("路径为空".to_string());
    }
    crate::shell::shell_open(p).map_err(|e| format!("打开路径失败: {}", e))
}

/// 在 Windows Terminal / PowerShell 里打开指定目录
#[tauri::command]
pub fn open_in_terminal(path: String) -> Result<(), String> {
    let p = path.trim();
    if p.is_empty() {
        return Err("路径为空".to_string());
    }
    // 优先尝试 Windows Terminal
    if Command::new("wt.exe").args(["-d", p]).spawn().is_ok() {
        return Ok(());
    }
    // 回退到 PowerShell
    let script = format!("Set-Location -LiteralPath \"{}\"", p);
    Command::new("powershell.exe")
        .args(["-NoExit", "-Command", &script])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("打开终端失败: {}", e))
}
