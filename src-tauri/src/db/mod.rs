pub mod models;

use models::*;
use rusqlite::{params, Connection, OptionalExtension, Result as SqlResult};
use std::path::PathBuf;
use std::sync::Mutex;

/// 数据库管理器
pub struct Database {
    pub conn: Mutex<Connection>,
    pub db_path: PathBuf,
}

impl Database {
    /// 初始化数据库（创建/打开 + 运行迁移）
    pub fn new(db_path: PathBuf) -> SqlResult<Self> {
        let conn = Connection::open(&db_path)?;
        let db = Database {
            conn: Mutex::new(conn),
            db_path,
        };
        db.migrate()?;
        Ok(db)
    }

    /// 数据库迁移（版本控制）
    fn migrate(&self) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();

        // 创建版本表
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_version (
                version INTEGER PRIMARY KEY
            );"
        )?;

        let current_version: i64 = conn
            .query_row("SELECT COALESCE(MAX(version), 0) FROM schema_version", [], |row| row.get(0))
            .unwrap_or(0);

        if current_version < 1 {
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS items (
                    id          INTEGER PRIMARY KEY AUTOINCREMENT,
                    name        TEXT NOT NULL,
                    pinyin      TEXT NOT NULL DEFAULT '',
                    acronym     TEXT NOT NULL DEFAULT '',
                    path        TEXT NOT NULL UNIQUE,
                    icon_path   TEXT,
                    item_type   TEXT NOT NULL DEFAULT 'application',
                    source      TEXT NOT NULL DEFAULT 'start_menu',
                    frequency   INTEGER NOT NULL DEFAULT 0,
                    last_launched TEXT,
                    created_at  TEXT NOT NULL,
                    updated_at  TEXT NOT NULL
                );

                CREATE VIRTUAL TABLE IF NOT EXISTS items_fts USING fts5(
                    name, pinyin, acronym,
                    content='items',
                    content_rowid='id',
                    tokenize='unicode61'
                );

                -- 同步触发器：插入时自动同步 FTS
                CREATE TRIGGER IF NOT EXISTS items_ai AFTER INSERT ON items BEGIN
                    INSERT INTO items_fts(rowid, name, pinyin, acronym)
                    VALUES (new.id, new.name, new.pinyin, new.acronym);
                END;

                -- 同步触发器：删除时自动同步 FTS
                CREATE TRIGGER IF NOT EXISTS items_ad AFTER DELETE ON items BEGIN
                    INSERT INTO items_fts(items_fts, rowid, name, pinyin, acronym)
                    VALUES ('delete', old.id, old.name, old.pinyin, old.acronym);
                END;

                -- 同步触发器：更新时自动同步 FTS
                CREATE TRIGGER IF NOT EXISTS items_au AFTER UPDATE ON items BEGIN
                    INSERT INTO items_fts(items_fts, rowid, name, pinyin, acronym)
                    VALUES ('delete', old.id, old.name, old.pinyin, old.acronym);
                    INSERT INTO items_fts(rowid, name, pinyin, acronym)
                    VALUES (new.id, new.name, new.pinyin, new.acronym);
                END;

                -- 使用频率排序索引
                CREATE INDEX IF NOT EXISTS idx_items_frequency ON items(frequency DESC);
                -- 按来源查询索引
                CREATE INDEX IF NOT EXISTS idx_items_source ON items(source);
                -- 按类型查询索引
                CREATE INDEX IF NOT EXISTS idx_items_type ON items(item_type);",

            )?;
            conn.execute("INSERT INTO schema_version (version) VALUES (1)", [])?;
        }

        if current_version < 2 {
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS pinned_commands (
                    id          INTEGER PRIMARY KEY AUTOINCREMENT,
                    item_id     INTEGER,
                    name        TEXT NOT NULL,
                    pinyin      TEXT NOT NULL DEFAULT '',
                    acronym     TEXT NOT NULL DEFAULT '',
                    path        TEXT NOT NULL,
                    icon_path   TEXT,
                    item_type   TEXT NOT NULL DEFAULT 'application',
                    sort_order  INTEGER NOT NULL DEFAULT 0,
                    created_at  TEXT NOT NULL
                );

                CREATE INDEX IF NOT EXISTS idx_pinned_order ON pinned_commands(sort_order);

                CREATE TABLE IF NOT EXISTS local_shortcuts (
                    id          INTEGER PRIMARY KEY AUTOINCREMENT,
                    name        TEXT NOT NULL,
                    alias       TEXT,
                    path        TEXT NOT NULL UNIQUE,
                    shortcut_type TEXT NOT NULL DEFAULT 'file',
                    icon_path   TEXT,
                    pinyin      TEXT NOT NULL DEFAULT '',
                    acronym     TEXT NOT NULL DEFAULT '',
                    created_at  TEXT NOT NULL
                );",
            )?;
            conn.execute("INSERT INTO schema_version (version) VALUES (2)", [])?;
        }

        Ok(())
    }

    /// 插入或更新项（按 path 去重）
    pub fn upsert_item(&self, item: &Item) -> SqlResult<i64> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO items (name, pinyin, acronym, path, icon_path, item_type, source, frequency, last_launched, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)
             ON CONFLICT(path) DO UPDATE SET
                name = excluded.name,
                pinyin = excluded.pinyin,
                acronym = excluded.acronym,
                icon_path = excluded.icon_path,
                item_type = excluded.item_type,
                source = excluded.source,
                updated_at = excluded.updated_at",
            params![
                item.name,
                item.pinyin,
                item.acronym,
                item.path,
                item.icon_path,
                item.item_type,
                item.source,
                item.frequency,
                item.last_launched,
                now,
            ],
        )?;

        Ok(conn.last_insert_rowid())
    }

    /// 批量插入（事务）
    pub fn upsert_items_batch(&self, items: &[Item]) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute("BEGIN TRANSACTION", [])?;
        for item in items {
            conn.execute(
                "INSERT INTO items (name, pinyin, acronym, path, icon_path, item_type, source, frequency, last_launched, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)
                 ON CONFLICT(path) DO UPDATE SET
                    name = excluded.name,
                    pinyin = excluded.pinyin,
                    acronym = excluded.acronym,
                    icon_path = excluded.icon_path,
                    item_type = excluded.item_type,
                    source = excluded.source,
                    updated_at = excluded.updated_at",
                params![
                    item.name,
                    item.pinyin,
                    item.acronym,
                    item.path,
                    item.icon_path,
                    item.item_type,
                    item.source,
                    item.frequency,
                    item.last_launched,
                    now,
                ],
            )?;
        }
        conn.execute("COMMIT", [])?;
        Ok(())
    }

    /// 按路径查询 id
    pub fn get_id_by_path(&self, path: &str) -> SqlResult<Option<i64>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id FROM items WHERE path = ?1",
            params![path],
            |row| row.get(0),
        ).optional()
    }

    /// 按路径删除项
    pub fn delete_by_path(&self, path: &str) -> SqlResult<usize> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM items WHERE path = ?1", params![path])
    }

    /// 按来源删除所有项
    pub fn delete_by_source(&self, source: &str) -> SqlResult<usize> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM items WHERE source = ?1", params![source])
    }

    /// 清空所有项
    pub fn clear_all_items(&self) -> SqlResult<usize> {
        let conn = self.conn.lock().unwrap();
        let count = conn.execute("DELETE FROM items", [])?;
        // 重建 FTS 索引
        conn.execute_batch(
            "INSERT INTO items_fts(items_fts) VALUES('rebuild');"
        )?;
        Ok(count)
    }

    /// 按来源查询所有项
    pub fn get_items_by_source(&self, source: &str) -> SqlResult<Vec<Item>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, pinyin, acronym, path, icon_path, item_type, source, frequency, last_launched, created_at, updated_at
             FROM items WHERE source = ?1 ORDER BY name"
        )?;

        let items = stmt.query_map(params![source], |row| {
            Ok(Item {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                pinyin: row.get(2)?,
                acronym: row.get(3)?,
                path: row.get(4)?,
                icon_path: row.get(5)?,
                item_type: row.get(6)?,
                source: row.get(7)?,
                frequency: row.get(8)?,
                last_launched: row.get(9)?,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        })?.collect::<SqlResult<Vec<_>>>()?;

        Ok(items)
    }

    /// 更新使用频率和最后启动时间
    pub fn record_launch(&self, id: i64) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE items SET frequency = frequency + 1, last_launched = ?1, updated_at = ?1 WHERE id = ?2",
            params![now, id],
        )?;
        Ok(())
    }

    /// 按路径更新使用频率和最后启动时间
    pub fn record_launch_by_path(&self, path: &str) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE items SET frequency = frequency + 1, last_launched = ?1, updated_at = ?1 WHERE path = ?2",
            params![now, path],
        )?;
        Ok(())
    }

    /// 获取数据库中的项总数
    pub fn count_items(&self) -> SqlResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT COUNT(*) FROM items", [], |row| row.get(0))
    }

    /// 获取所有项（用于加载到内存索引）
    pub fn get_all_items(&self) -> SqlResult<Vec<Item>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, pinyin, acronym, path, icon_path, item_type, source, frequency, last_launched, created_at, updated_at
             FROM items ORDER BY name"
        )?;

        let items = stmt.query_map([], |row| {
            Ok(Item {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                pinyin: row.get(2)?,
                acronym: row.get(3)?,
                path: row.get(4)?,
                icon_path: row.get(5)?,
                item_type: row.get(6)?,
                source: row.get(7)?,
                frequency: row.get(8)?,
                last_launched: row.get(9)?,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        })?.collect::<SqlResult<Vec<_>>>()?;

        Ok(items)
    }

    /// 重建 FTS 索引（全量扫描后调用，确保同步）
    #[allow(dead_code)]
    /// 清除所有使用记录（frequency 归零，last_launched 置空）
    pub fn clear_launch_history(&self) -> SqlResult<usize> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE items SET frequency = 0, last_launched = NULL",
            [],
        )
    }

    pub fn rebuild_fts(&self) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "INSERT INTO items_fts(items_fts) VALUES('rebuild');"
        )?;
        Ok(())
    }

    // ===== 固定指令 =====

    /// 获取所有固定指令
    pub fn get_pinned_commands(&self) -> SqlResult<Vec<PinnedCommand>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, item_id, name, pinyin, acronym, path, icon_path, item_type, sort_order, created_at
             FROM pinned_commands ORDER BY sort_order, created_at"
        )?;

        let items = stmt.query_map([], |row| {
            Ok(PinnedCommand {
                id: Some(row.get(0)?),
                item_id: row.get(1)?,
                name: row.get(2)?,
                pinyin: row.get(3)?,
                acronym: row.get(4)?,
                path: row.get(5)?,
                icon_path: row.get(6)?,
                item_type: row.get(7)?,
                sort_order: row.get(8)?,
                created_at: row.get(9)?,
            })
        })?.collect::<SqlResult<Vec<_>>>()?;

        Ok(items)
    }

    /// 添加固定指令
    pub fn pin_command(&self, item_id: Option<i64>, name: &str, pinyin: &str, acronym: &str, path: &str, icon_path: Option<&str>, item_type: &str) -> SqlResult<i64> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        // 获取当前最大排序值
        let max_order: i64 = conn.query_row(
            "SELECT COALESCE(MAX(sort_order), 0) FROM pinned_commands",
            [],
            |row| row.get(0),
        )?;

        conn.execute(
            "INSERT INTO pinned_commands (item_id, name, pinyin, acronym, path, icon_path, item_type, sort_order, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![item_id, name, pinyin, acronym, path, icon_path, item_type, max_order + 1, now],
        )?;

        Ok(conn.last_insert_rowid())
    }

    /// 取消固定指令
    pub fn unpin_command(&self, id: i64) -> SqlResult<bool> {
        let conn = self.conn.lock().unwrap();
        let affected = conn.execute("DELETE FROM pinned_commands WHERE id = ?1", params![id])?;
        Ok(affected > 0)
    }

    /// 按路径取消固定
    pub fn unpin_command_by_path(&self, path: &str) -> SqlResult<bool> {
        let conn = self.conn.lock().unwrap();
        let affected = conn.execute("DELETE FROM pinned_commands WHERE path = ?1", params![path])?;
        Ok(affected > 0)
    }

    /// 更新固定指令排序
    pub fn update_pinned_order(&self, updates: &[(i64, i64)]) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("BEGIN TRANSACTION", [])?;
        for (id, order) in updates {
            conn.execute(
                "UPDATE pinned_commands SET sort_order = ?1 WHERE id = ?2",
                params![order, id],
            )?;
        }
        conn.execute("COMMIT", [])?;
        Ok(())
    }

    // ===== 本地快捷方式 =====

    /// 获取所有本地快捷方式
    pub fn get_local_shortcuts(&self) -> SqlResult<Vec<LocalShortcut>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, alias, path, shortcut_type, icon_path, pinyin, acronym, created_at
             FROM local_shortcuts ORDER BY created_at DESC"
        )?;

        let items = stmt.query_map([], |row| {
            Ok(LocalShortcut {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                alias: row.get(2)?,
                path: row.get(3)?,
                shortcut_type: row.get(4)?,
                icon_path: row.get(5)?,
                pinyin: row.get(6)?,
                acronym: row.get(7)?,
                created_at: row.get(8)?,
            })
        })?.collect::<SqlResult<Vec<_>>>()?;

        Ok(items)
    }

    /// 添加本地快捷方式
    pub fn add_local_shortcut(&self, name: &str, alias: Option<&str>, path: &str, shortcut_type: &str, icon_path: Option<&str>, pinyin: &str, acronym: &str) -> SqlResult<i64> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "INSERT OR REPLACE INTO local_shortcuts (name, alias, path, shortcut_type, icon_path, pinyin, acronym, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![name, alias, path, shortcut_type, icon_path, pinyin, acronym, now],
        )?;

        Ok(conn.last_insert_rowid())
    }

    /// 删除本地快捷方式
    pub fn delete_local_shortcut(&self, id: i64) -> SqlResult<bool> {
        let conn = self.conn.lock().unwrap();
        let affected = conn.execute("DELETE FROM local_shortcuts WHERE id = ?1", params![id])?;
        Ok(affected > 0)
    }

    /// 更新本地快捷方式别名
    pub fn update_local_shortcut_alias(&self, id: i64, alias: &str, pinyin: &str, acronym: &str) -> SqlResult<bool> {
        let conn = self.conn.lock().unwrap();
        let affected = conn.execute(
            "UPDATE local_shortcuts SET alias = ?1, pinyin = ?2, acronym = ?3 WHERE id = ?4",
            params![alias, pinyin, acronym, id],
        )?;
        Ok(affected > 0)
    }
}
