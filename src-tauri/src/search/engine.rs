use std::sync::Arc;

use crate::db::models::*;
use crate::db::Database;
use crate::search::memory::MemoryIndex;

pub struct SearchEngine {
    db: Arc<Database>,
    index: Arc<MemoryIndex>,
}

impl SearchEngine {
    pub fn new(db: Arc<Database>) -> Self {
        let index = Arc::new(MemoryIndex::new());
        // 启动时加载数据到内存
        index.load_from_db(&db);
        SearchEngine { db, index }
    }

    /// 获取内存索引（供扫描后更新用）
    pub fn index(&self) -> &Arc<MemoryIndex> {
        &self.index
    }

    pub fn search(&self, query: &str) -> Vec<SearchResult> {
        self.index.search(query)
    }

    pub fn get_recent(&self, limit: usize) -> Vec<SearchResult> {
        self.index.get_recent(limit)
    }
}
