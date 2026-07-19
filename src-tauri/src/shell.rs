use std::process::Command;

/// 跨平台打开文件/URL
pub fn shell_open(target: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        // 直接用 cmd /C start，让 Windows shell 处理中文路径
        let status = Command::new("cmd.exe")
            .args(["/C", "start", "", target])
            .spawn()
            .and_then(|mut child| child.wait());
        match status {
            Ok(s) if s.success() => Ok(()),
            _ => {
                // 回退：如果是 URL 则用浏览器打开
                if target.starts_with("http://") || target.starts_with("https://") {
                    Command::new("cmd.exe")
                        .args(["/C", "start", "", target])
                        .spawn()
                        .map(|_| ())
                        .map_err(|e| format!("Failed to open URL: {}", e))
                } else {
                    Err(format!("Failed to open: {}", target))
                }
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        open::that(target).map_err(|e| e.to_string())
    }
}

/// 打开文件夹并选中文件
pub fn shell_show_in_folder(path: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let arg = format!("/select,{}", path);
        Command::new("explorer.exe")
            .arg(&arg)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Failed to show in folder: {}", e))
    }
    #[cfg(not(target_os = "windows"))]
    {
        open::that(path).map_err(|e| e.to_string())
    }
}
