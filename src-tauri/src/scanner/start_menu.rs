use std::path::PathBuf;

/// 要跳过的文件夹名称（ZTools 风格）
const SKIP_FOLDERS: &[&str] = &[
    "sdk", "doc", "docs", "samples", "sample",
    "examples", "example", "demos", "demo", "documentation",
];

/// 公共接口：供 ScanManager 在 watch 事件中使用
pub fn should_skip_name_custom(name: &str) -> bool {
    should_skip_name(name)
}

fn should_skip_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    // 匹配前缀
    if lower.starts_with("uninstall") || lower.starts_with("卸载") {
        return true;
    }
    // 匹配后缀
    if lower.ends_with("卸载") {
        return true;
    }
    // 匹配完整关键词
    let keywords = [
        "website", "网站", "帮助", "help", "readme", "read me",
        "文档", "manual", "license", "documentation",
    ];
    keywords.iter().any(|k| lower == *k)
}

#[derive(Debug, Clone)]
pub struct ShortcutInfo {
    pub display_name: String,
    pub target_path: String,
    pub icon_path: Option<String>,
    pub lnk_path: PathBuf,
}

/// 扫描开始菜单 Programs（用户 + 系统），原函数名保留兼容
pub fn scan_start_menu() -> Vec<ShortcutInfo> {
    let mut results = Vec::new();

    if let Some(user_start_menu) = dirs::data_dir() {
        let user_programs = user_start_menu.join("Microsoft\\Windows\\Start Menu\\Programs");
        if user_programs.exists() {
            tracing::info!("Scanning user Start Menu: {:?}", user_programs);
            results.extend(scan_lnk_recursive(&user_programs, true));
        }
    }

    let common_programs = PathBuf::from(r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs");
    if common_programs.exists() {
        tracing::info!("Scanning common Start Menu: {:?}", common_programs);
        results.extend(scan_lnk_recursive(&common_programs, true));
    }

    results
}

/// 扫描桌面快捷方式
pub fn scan_desktop_shortcuts() -> Vec<ShortcutInfo> {
    let mut results = Vec::new();

    if let Some(user_desktop) = dirs::desktop_dir() {
        if user_desktop.exists() {
            tracing::info!("Scanning user desktop: {:?}", user_desktop);
            results.extend(scan_lnk_recursive(&user_desktop, false));
        }
    }

    let public_desktop = PathBuf::from(r"C:\Users\Public\Desktop");
    if public_desktop.exists() {
        tracing::info!("Scanning public desktop: {:?}", public_desktop);
        results.extend(scan_lnk_recursive(&public_desktop, false));
    }

    results
}

fn scan_lnk_recursive(dir: &PathBuf, check_skip_folders: bool) -> Vec<ShortcutInfo> {
    let mut results = Vec::new();

    // 跳过 SDK / 文档等开发相关文件夹
    if check_skip_folders {
        if let Some(name) = dir.file_name().and_then(|s| s.to_str()) {
            if SKIP_FOLDERS.iter().any(|skip| name.eq_ignore_ascii_case(skip)) {
                tracing::debug!("Skipping folder: {:?}", dir);
                return results;
            }
        }
    }

    match std::fs::read_dir(dir) {
        Ok(entries) => {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    results.extend(scan_lnk_recursive(&path, check_skip_folders));
                } else if path.extension().map(|e| e.to_str().unwrap_or("")) == Some("lnk") {
                    match resolve_lnk_native(&path) {
                        Some(info) => {
                            if !should_skip_name(&info.display_name) {
                                results.push(info);
                            }
                        }
                        None => {
                            let name = path.file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("Unknown")
                                .to_string();
                            if !should_skip_name(&name) {
                                results.push(ShortcutInfo {
                                    display_name: name,
                                    target_path: path.to_string_lossy().to_string(),
                                    icon_path: None,
                                    lnk_path: path,
                                });
                            }
                        }
                    }
                }
            }
        }
        Err(e) => {
            tracing::warn!("Failed to read directory {:?}: {}", dir, e);
        }
    }

    results
}

/// 使用 lnk crate 原生解析 .lnk 文件（零 PowerShell 进程创建）
pub fn resolve_lnk_native(path: &PathBuf) -> Option<ShortcutInfo> {
    let display_name = path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown")
        .to_string();

    let shortcut = lnk::ShellLink::open(path).ok()?;

    // 从 LinkInfo 获取目标路径：优先 Unicode，避免 ANSI 路径中文乱码
    let target_path = if let Some(info) = shortcut.link_info().as_ref() {
        let base_unicode = info.local_base_path_unicode()
            .as_ref()
            .filter(|s| !s.is_empty());
        let suffix_unicode = info.common_path_suffix_unicode()
            .as_ref()
            .filter(|s| !s.is_empty());

        if let (Some(b), Some(s)) = (base_unicode, suffix_unicode) {
            format!("{}{}", b, s)
        } else if let Some(b) = base_unicode {
            b.clone()
        } else {
            // 回退到 ANSI，但跳过含非 ASCII 的路径（中文会乱码）
            let default_empty = String::new();
            let ansi = info.local_base_path().as_ref().unwrap_or(&default_empty);
            if ansi.bytes().any(|b| b > 127) {
                return None;
            }
            let suffix = info.common_path_suffix();
            format!("{}{}", ansi, suffix)
        }
    } else {
        return None;
    };

    if target_path.is_empty() {
        return None;
    }

    // 获取图标路径
    let icon_path = shortcut.icon_location().as_ref().and_then(|loc| {
        if loc.is_empty() || loc.starts_with(',') {
            None
        } else {
            Some(loc.clone())
        }
    });

    Some(ShortcutInfo {
        display_name,
        target_path,
        icon_path,
        lnk_path: path.clone(),
    })
}
