use serde::{Deserialize, Serialize};

/// 剪贴板条目类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ClipboardItemType {
    Text,
    Image,
    File,
}

impl ClipboardItemType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ClipboardItemType::Text => "text",
            ClipboardItemType::Image => "image",
            ClipboardItemType::File => "file",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "image" => ClipboardItemType::Image,
            "file" => ClipboardItemType::File,
            _ => ClipboardItemType::Text,
        }
    }
}

/// 剪贴板条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardItem {
    pub id: String,
    pub content_type: ClipboardItemType,
    pub content: Option<String>,    // 文本内容或图片路径
    pub preview: Option<String>,    // 预览文本
    pub hash: String,               // 内容哈希（去重用）
    pub source_app: Option<String>, // 来源应用名
    pub created_at: String,         // 创建时间 ISO8601
}

/// 剪贴板搜索结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardSearchResult {
    pub item: ClipboardItem,
    pub score: f64,
}

/// 剪贴板统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardStats {
    pub total_items: i64,
    pub text_count: i64,
    pub image_count: i64,
    pub file_count: i64,
}
