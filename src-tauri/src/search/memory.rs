use crate::db::models::{Item, SearchResult};
use std::sync::RwLock;

/// 内存搜索索引
pub struct MemoryIndex {
    items: RwLock<Vec<IndexEntry>>,
}

#[derive(Clone)]
struct IndexEntry {
    id: i64,
    name: String,
    name_lower: String,
    pinyin: String,
    acronym: String,
    path: String,
    icon_path: Option<String>,
    item_type: String,
    source: String,
    frequency: i64,
    last_launched: Option<String>,
}

impl MemoryIndex {
    pub fn new() -> Self {
        Self {
            items: RwLock::new(Vec::new()),
        }
    }

    /// 从数据库加载所有数据到内存
    pub fn load_from_db(&self, db: &crate::db::Database) {
        let items = db.get_all_items().unwrap_or_default();
        let entries: Vec<IndexEntry> = items
            .into_iter()
            .map(|item| IndexEntry {
                id: item.id.unwrap_or(0),
                name: item.name.clone(),
                name_lower: item.name.to_lowercase(),
                pinyin: item.pinyin.clone(),
                acronym: item.acronym.clone(),
                path: item.path,
                icon_path: item.icon_path,
                item_type: item.item_type,
                source: item.source,
                frequency: item.frequency,
                last_launched: item.last_launched,
            })
            .collect();

        tracing::info!("MemoryIndex loaded {} items", entries.len());
        if let Ok(mut items) = self.items.write() {
            *items = entries;
        }
    }

    /// 增量更新：添加或更新单个条目
    pub fn upsert(&self, item: &Item) {
        if let Ok(mut items) = self.items.write() {
            if let Some(existing) = items.iter_mut().find(|e| e.path == item.path) {
                existing.name = item.name.clone();
                existing.name_lower = item.name.to_lowercase();
                existing.pinyin = item.pinyin.clone();
                existing.acronym = item.acronym.clone();
                existing.icon_path = item.icon_path.clone();
                existing.item_type = item.item_type.clone();
                existing.source = item.source.clone();
            } else {
                items.push(IndexEntry {
                    id: item.id.unwrap_or(0),
                    name: item.name.clone(),
                    name_lower: item.name.to_lowercase(),
                    pinyin: item.pinyin.clone(),
                    acronym: item.acronym.clone(),
                    path: item.path.clone(),
                    icon_path: item.icon_path.clone(),
                    item_type: item.item_type.clone(),
                    source: item.source.clone(),
                    frequency: item.frequency,
                    last_launched: item.last_launched.clone(),
                });
            }
        }
    }

    /// 启动后更新频率和最近启动时间
    pub fn record_launch(&self, path: &str) {
        if let Ok(mut items) = self.items.write() {
            if let Some(entry) = items.iter_mut().find(|e| e.path == path) {
                entry.frequency += 1;
                entry.last_launched = Some(chrono::Utc::now().to_rfc3339());
            }
        }
    }

    /// 删除指定路径的条目
    pub fn remove(&self, path: &str) {
        if let Ok(mut items) = self.items.write() {
            items.retain(|e| e.path != path);
        }
    }

    /// 重新加载整个索引
    pub fn reload(&self, db: &crate::db::Database) {
        self.load_from_db(db);
    }

    /// 模糊搜索
    pub fn search(&self, query: &str) -> Vec<SearchResult> {
        if query.trim().is_empty() {
            return self.get_recent(20);
        }

        let q = query.trim().to_lowercase();
        let items = match self.items.read() {
            Ok(items) => items.clone(),
            Err(_) => return Vec::new(),
        };

        let mut scored: Vec<(f64, IndexEntry)> = items
            .into_iter()
            .filter_map(|entry| {
                let score = calculate_score(&entry, &q);
                if score > 0.0 {
                    Some((score, entry))
                } else {
                    None
                }
            })
            .collect();

        // 按分数降序排序
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

        // 按名称去重：同名只保留分数最高的那条
        let mut seen_names = std::collections::HashSet::new();
        scored.retain(|(_, entry)| seen_names.insert(entry.name_lower.clone()));

        // 取前 20 条
        scored
            .into_iter()
            .take(20)
            .map(|(score, entry)| SearchResult {
                id: entry.id,
                name: entry.name,
                pinyin: entry.pinyin,
                acronym: entry.acronym,
                path: entry.path,
                icon_path: entry.icon_path,
                item_type: entry.item_type,
                source: entry.source,
                frequency: entry.frequency,
                last_launched: entry.last_launched,
                score,
            })
            .collect()
    }

    /// 获取最近使用的条目
    pub fn get_recent(&self, limit: usize) -> Vec<SearchResult> {
        let items = match self.items.read() {
            Ok(items) => items.clone(),
            Err(_) => return Vec::new(),
        };

        let mut recent: Vec<IndexEntry> = items
            .into_iter()
            .filter(|e| e.last_launched.is_some())
            .collect();

        recent.sort_by(|a, b| {
            b.last_launched
                .as_ref()
                .cmp(&a.last_launched.as_ref())
        });

        recent
            .into_iter()
            .take(limit)
            .map(|entry| SearchResult {
                id: entry.id,
                name: entry.name,
                pinyin: entry.pinyin,
                acronym: entry.acronym,
                path: entry.path,
                icon_path: entry.icon_path,
                item_type: entry.item_type,
                source: entry.source,
                frequency: entry.frequency,
                last_launched: entry.last_launched,
                score: 0.0,
            })
            .collect()
    }
}

/// 计算匹配分数（仿 Fuse.js 的评分逻辑）
fn calculate_score(entry: &IndexEntry, query: &str) -> f64 {
    let mut best_score: f64 = 0.0;

    // 1. 名称完全匹配 → 100
    if entry.name_lower == query {
        return 100.0;
    }

    // 2. 名称前缀匹配 → 80
    if entry.name_lower.starts_with(query) {
        best_score = best_score.max(80.0);
    }

    // 3. 名称包含匹配 → 50
    if entry.name_lower.contains(query) {
        best_score = best_score.max(50.0);
    }

    // 4. 拼音完全匹配 → 95
    if entry.pinyin == query {
        best_score = best_score.max(95.0);
    }

    // 5. 拼音前缀匹配 → 70
    if entry.pinyin.starts_with(query) {
        best_score = best_score.max(70.0);
    }

    // 6. 拼音包含匹配 → 40
    if entry.pinyin.contains(query) {
        best_score = best_score.max(40.0);
    }

    // 7. 首字母缩写匹配 → 60
    if entry.acronym.starts_with(query) {
        best_score = best_score.max(60.0);
    }

    // 8. 首字母缩写包含 → 35
    if entry.acronym.contains(query) {
        best_score = best_score.max(35.0);
    }

    // 9. 模糊子序列匹配（如 "wechat" 匹配 "WeChat"）
    if best_score == 0.0 && is_subsequence(query, &entry.name_lower) {
        let span = entry.name_lower.len();
        let query_len = query.len();
        best_score = best_score.max(10.0 * (query_len as f64 / span as f64));
    }

    // 10. 拼音子序列匹配
    if best_score == 0.0 && is_subsequence(query, &entry.pinyin) {
        let span = entry.pinyin.len();
        let query_len = query.len();
        best_score = best_score.max(8.0 * (query_len as f64 / span as f64));
    }

    // 频率加成
    if best_score > 0.0 {
        best_score += entry.frequency as f64 * 0.1;
    }

    best_score
}

/// 检查 query 是否是 text 的子序列
fn is_subsequence(query: &str, text: &str) -> bool {
    let mut text_iter = text.chars();
    query.chars().all(|c| text_iter.any(|t| t == c))
}
