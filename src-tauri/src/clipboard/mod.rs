pub mod models;

use models::*;
use rusqlite::{params, Connection, Result as SqlResult};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use sha2::{Sha256, Digest};
use tauri::{Emitter, Manager};

/// 剪贴板管理器
pub struct ClipboardManager {
    conn: Arc<Mutex<Connection>>,
    last_hash: Mutex<String>,
    max_items: usize,
    poll_interval: Duration,
}

impl ClipboardManager {
    pub fn new(conn: Arc<Mutex<Connection>>) -> Self {
        let manager = Self {
            conn,
            last_hash: Mutex::new(String::new()),
            max_items: 500,
            poll_interval: Duration::from_millis(500),
        };
        manager.init_table();
        manager
    }

    /// 初始化剪贴板表
    fn init_table(&self) {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS clipboard_items (
                id TEXT PRIMARY KEY,
                content_type TEXT NOT NULL,
                content TEXT,
                preview TEXT,
                hash TEXT NOT NULL,
                source_app TEXT,
                created_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_clipboard_hash ON clipboard_items(hash);
            CREATE INDEX IF NOT EXISTS idx_clipboard_created ON clipboard_items(created_at DESC);",
        ).expect("Failed to create clipboard table");
    }

    /// 计算内容哈希
    fn compute_hash(content: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(content.as_bytes());
        let result = hasher.finalize();
        result.iter().map(|b| format!("{:02x}", b)).collect()
    }

    /// 启动剪贴板监听（轮询模式）
    pub fn start_monitoring(app_handle: tauri::AppHandle) {
        let manager = Self::new_for_monitoring(&app_handle);
        std::thread::spawn(move || {
            let mut clipboard = arboard::Clipboard::new().ok();
            let mut last_check = Instant::now();

            loop {
                if last_check.elapsed() >= manager.poll_interval {
                    if let Some(ref mut cb) = clipboard {
                        if let Ok(text) = cb.get_text() {
                            if !text.is_empty() {
                                let hash = Self::compute_hash(&text);
                                let mut last_hash = manager.last_hash.lock().unwrap();
                                if *last_hash != hash {
                                    *last_hash = hash.clone();
                                    let item = ClipboardItem {
                                        id: uuid::Uuid::new_v4().to_string(),
                                        content_type: ClipboardItemType::Text,
                                        content: Some(text.clone()),
                                        preview: Some(text.chars().take(200).collect()),
                                        hash,
                                        source_app: None,
                                        created_at: chrono::Utc::now().to_rfc3339(),
                                    };
                                    manager.save_item(&item);
                                    let _ = app_handle.emit("clipboard-changed", &item);
                                }
                            }
                        }
                    }
                    last_check = Instant::now();
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        });
    }

    fn new_for_monitoring(app_handle: &tauri::AppHandle) -> Self {
        let app_dir = app_handle.path().app_data_dir().expect("Failed to get app data dir");
        let db_path = app_dir.join("tidydesk.db");
        let conn = Connection::open(&db_path).expect("Failed to open database");
        let conn = Arc::new(Mutex::new(conn));

        let manager = Self {
            conn,
            last_hash: Mutex::new(String::new()),
            max_items: 500,
            poll_interval: Duration::from_millis(500),
        };
        manager.init_table();
        manager
    }

    /// 保存剪贴板条目
    fn save_item(&self, item: &ClipboardItem) {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO clipboard_items (id, content_type, content, preview, hash, source_app, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                item.id,
                item.content_type.as_str(),
                item.content,
                item.preview,
                item.hash,
                item.source_app,
                item.created_at,
            ],
        ).ok();

        // 清理旧条目
        conn.execute(
            "DELETE FROM clipboard_items WHERE id NOT IN (
                SELECT id FROM clipboard_items ORDER BY created_at DESC LIMIT ?1
            )",
            params![self.max_items as i64],
        ).ok();
    }

    /// 获取剪贴板历史
    pub fn get_history(&self, page: usize, page_size: usize, filter: Option<&str>) -> SqlResult<(Vec<ClipboardItem>, i64)> {
        let conn = self.conn.lock().unwrap();
        let offset = (page * page_size) as i64;
        let limit = page_size as i64;

        let (items, total) = if let Some(keyword) = filter {
            let like_pattern = format!("%{}%", keyword);
            let total: i64 = conn.query_row(
                "SELECT COUNT(*) FROM clipboard_items WHERE content LIKE ?1 OR preview LIKE ?1",
                params![like_pattern],
                |row| row.get(0),
            )?;

            let items = conn.prepare(
                "SELECT id, content_type, content, preview, hash, source_app, created_at
                 FROM clipboard_items WHERE content LIKE ?1 OR preview LIKE ?1
                 ORDER BY created_at DESC LIMIT ?2 OFFSET ?3"
            )?
            .query_map(params![like_pattern, limit, offset], |row| {
                Ok(ClipboardItem {
                    id: row.get(0)?,
                    content_type: ClipboardItemType::from_str(&row.get::<_, String>(1)?),
                    content: row.get(2)?,
                    preview: row.get(3)?,
                    hash: row.get(4)?,
                    source_app: row.get(5)?,
                    created_at: row.get(6)?,
                })
            })?
            .collect::<SqlResult<Vec<_>>>()?;

            (items, total)
        } else {
            let total: i64 = conn.query_row(
                "SELECT COUNT(*) FROM clipboard_items",
                [],
                |row| row.get(0),
            )?;

            let items = conn.prepare(
                "SELECT id, content_type, content, preview, hash, source_app, created_at
                 FROM clipboard_items ORDER BY created_at DESC LIMIT ?1 OFFSET ?2"
            )?
            .query_map(params![limit, offset], |row| {
                Ok(ClipboardItem {
                    id: row.get(0)?,
                    content_type: ClipboardItemType::from_str(&row.get::<_, String>(1)?),
                    content: row.get(2)?,
                    preview: row.get(3)?,
                    hash: row.get(4)?,
                    source_app: row.get(5)?,
                    created_at: row.get(6)?,
                })
            })?
            .collect::<SqlResult<Vec<_>>>()?;

            (items, total)
        };

        Ok((items, total))
    }

    /// 搜索剪贴板
    pub fn search(&self, keyword: &str) -> SqlResult<Vec<ClipboardItem>> {
        let conn = self.conn.lock().unwrap();
        let like_pattern = format!("%{}%", keyword);

        let items = conn.prepare(
            "SELECT id, content_type, content, preview, hash, source_app, created_at
             FROM clipboard_items WHERE content LIKE ?1 OR preview LIKE ?1
             ORDER BY created_at DESC LIMIT 50"
        )?
        .query_map(params![like_pattern], |row| {
            Ok(ClipboardItem {
                id: row.get(0)?,
                content_type: ClipboardItemType::from_str(&row.get::<_, String>(1)?),
                content: row.get(2)?,
                preview: row.get(3)?,
                hash: row.get(4)?,
                source_app: row.get(5)?,
                created_at: row.get(6)?,
            })
        })?
        .collect::<SqlResult<Vec<_>>>()?;

        Ok(items)
    }

    /// 删除剪贴板条目
    pub fn delete_item(&self, id: &str) -> SqlResult<bool> {
        let conn = self.conn.lock().unwrap();
        let affected = conn.execute(
            "DELETE FROM clipboard_items WHERE id = ?1",
            params![id],
        )?;
        Ok(affected > 0)
    }

    /// 清空剪贴板历史
    pub fn clear(&self, content_type: Option<&str>) -> SqlResult<i64> {
        let conn = self.conn.lock().unwrap();
        let affected = if let Some(ct) = content_type {
            conn.execute(
                "DELETE FROM clipboard_items WHERE content_type = ?1",
                params![ct],
            )?
        } else {
            conn.execute("DELETE FROM clipboard_items", [])?
        };
        Ok(affected as i64)
    }

    /// 获取剪贴板统计
    pub fn get_stats(&self) -> SqlResult<ClipboardStats> {
        let conn = self.conn.lock().unwrap();
        let total = conn.query_row("SELECT COUNT(*) FROM clipboard_items", [], |row| row.get(0))?;
        let text = conn.query_row("SELECT COUNT(*) FROM clipboard_items WHERE content_type = 'text'", [], |row| row.get(0))?;
        let image = conn.query_row("SELECT COUNT(*) FROM clipboard_items WHERE content_type = 'image'", [], |row| row.get(0))?;
        let file = conn.query_row("SELECT COUNT(*) FROM clipboard_items WHERE content_type = 'file'", [], |row| row.get(0))?;

        Ok(ClipboardStats {
            total_items: total,
            text_count: text,
            image_count: image,
            file_count: file,
        })
    }

    /// 写入文本到剪贴板
    pub fn write_text(&self, text: &str) -> bool {
        if let Ok(mut clipboard) = arboard::Clipboard::new() {
            clipboard.set_text(text.to_string()).is_ok()
        } else {
            false
        }
    }
}
