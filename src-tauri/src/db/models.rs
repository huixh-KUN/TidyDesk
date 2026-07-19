use serde::{Deserialize, Serialize};

/// 索引项类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ItemType {
    Application,
    File,
    Directory,
}

impl ItemType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ItemType::Application => "application",
            ItemType::File => "file",
            ItemType::Directory => "directory",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "application" => ItemType::Application,
            "file" => ItemType::File,
            _ => ItemType::Directory,
        }
    }
}

/// 索引来源
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ItemSource {
    StartMenu,
    Desktop,
}

impl ItemSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            ItemSource::StartMenu => "start_menu",
            ItemSource::Desktop => "desktop",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "start_menu" => ItemSource::StartMenu,
            _ => ItemSource::Desktop,
        }
    }
}

/// 数据库中的索引项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: Option<i64>,
    pub name: String,           // 显示名称
    pub pinyin: String,         // 全拼
    pub acronym: String,        // 拼音首字母缩写
    pub path: String,           // 完整路径
    pub icon_path: Option<String>, // 图标路径
    pub item_type: String,      // application / file / directory
    pub source: String,         // 来源标记
    pub frequency: i64,         // 使用次数
    pub last_launched: Option<String>, // 最后启动时间 ISO8601
    pub created_at: String,     // 创建时间
    pub updated_at: String,     // 更新时间
}

/// 搜索结果（含评分）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: i64,
    pub name: String,
    pub pinyin: String,
    pub acronym: String,
    pub path: String,
    pub icon_path: Option<String>,
    pub item_type: String,
    pub source: String,
    pub frequency: i64,
    pub last_launched: Option<String>,
    pub score: f64,
}

/// 固定指令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PinnedCommand {
    pub id: Option<i64>,
    pub item_id: Option<i64>,
    pub name: String,
    pub pinyin: String,
    pub acronym: String,
    pub path: String,
    pub icon_path: Option<String>,
    pub item_type: String,
    pub sort_order: i64,
    pub created_at: String,
}

/// 本地快捷方式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalShortcut {
    pub id: Option<i64>,
    pub name: String,
    pub alias: Option<String>,
    pub path: String,
    pub shortcut_type: String, // file / folder / app
    pub icon_path: Option<String>,
    pub pinyin: String,
    pub acronym: String,
    pub created_at: String,
}
