use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::db::models::{Item, ItemType};
use crate::scanner::to_pinyin;

/// 需要跳过的目录名
const SKIP_DIRS: &[&str] = &[
    "node_modules", ".git", ".svn", ".hg",
    "__pycache__", ".venv", "venv", ".env",
    "target", "build", "dist", ".next",
    "AppData", ".cache", ".npm", ".yarn",
    "$Recycle.Bin", "System Volume Information",
];

/// 需要跳过的文件扩展名（临时文件、系统文件等）
const SKIP_EXTS: &[&str] = &[
    "tmp", "temp", "bak", "swp", "swo",
    "lnk", "url", "ini", "thumbs.db", "desktop.ini",
];

/// 最大扫描深度
const MAX_DEPTH: usize = 6;

/// 最大文件数量限制
const MAX_FILES: usize = 5000;

/// 获取用户常用目录
pub fn get_user_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    
    // 使用 dirs crate 获取用户目录
    if let Some(home) = dirs::home_dir() {
        let common = [
            "Desktop", "Documents", "Downloads",
            "Pictures", "Videos", "Music",
        ];
        for name in &common {
            let path = home.join(name);
            if path.exists() && path.is_dir() {
                dirs.push(path);
            }
        }
    }
    
    dirs
}

/// 判断是否应该跳过该目录
fn should_skip_dir(name: &str) -> bool {
    let lower = name.to_lowercase();
    SKIP_DIRS.iter().any(|s| lower == s.to_lowercase())
}

/// 判断是否应该跳过该文件
fn should_skip_file(name: &str) -> bool {
    let lower = name.to_lowercase();
    
    // 跳过隐藏文件
    if lower.starts_with('.') {
        return true;
    }
    
    // 跳过特定扩展名
    if let Some(ext) = Path::new(name).extension() {
        let ext_str = ext.to_string_lossy().to_lowercase();
        if SKIP_EXTS.contains(&ext_str.as_str()) {
            return true;
        }
    }
    
    false
}

/// 获取文件类型
fn get_item_type(path: &Path) -> ItemType {
    if path.is_dir() {
        ItemType::Directory
    } else {
        ItemType::File
    }
}

/// 扫描单个目录下的文件
fn scan_dir(dir: &Path) -> Vec<Item> {
    let mut items = Vec::new();
    let now = chrono::Utc::now().to_rfc3339();
    
    for entry in WalkDir::new(dir)
        .max_depth(MAX_DEPTH)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            !should_skip_dir(&name)
        })
    {
        if items.len() >= MAX_FILES {
            break;
        }
        
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        
        let name = entry.file_name().to_string_lossy().to_string();
        
        // 跳过隐藏文件和特定文件
        if should_skip_file(&name) {
            continue;
        }
        
        let path = entry.path();
        let (pinyin, acronym) = to_pinyin(&name);
        let item_type = get_item_type(path);
        
        // 对于目录，图标路径设为 None（使用文件夹图标）
        // 对于文件，图标路径设为 None（使用文件图标）
        // 实际图标会在前端通过 extract_icon 获取
        let icon_path = None;
        
        items.push(Item {
            id: None,
            name,
            pinyin,
            acronym,
            path: path.to_string_lossy().to_string(),
            icon_path,
            item_type: item_type.as_str().to_string(),
            source: "file_scan".to_string(),
            frequency: 0,
            last_launched: None,
            created_at: now.clone(),
            updated_at: now.clone(),
        });
    }
    
    items
}

/// 扫描所有用户目录
pub fn scan_all_user_dirs() -> Vec<Item> {
    let dirs = get_user_dirs();
    let mut all_items = Vec::new();
    
    for dir in &dirs {
        tracing::info!("Scanning directory: {:?}", dir);
        let items = scan_dir(dir);
        tracing::info!("  Found {} items", items.len());
        all_items.extend(items);
    }
    
    tracing::info!("Total files found: {}", all_items.len());
    all_items
}