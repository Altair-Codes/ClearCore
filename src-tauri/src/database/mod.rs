use std::path::Path;
use std::sync::Mutex;

use rusqlite::{params, Connection};

use crate::models::{
    AppSettings, CleanHistoryRecord, CleanupMethod, QuarantineItem, RiskLevel, ScanCategory,
    WhitelistEntry,
};

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("SQLite 错误: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("序列化错误: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("数据库锁异常")]
    Lock,
}

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open(db_path: &Path) -> Result<Self, DbError> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        let conn = Connection::open(db_path)?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        Ok(db)
    }

    pub fn open_in_memory() -> Result<Self, DbError> {
        let conn = Connection::open_in_memory()?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS clean_batches (
                batch_id TEXT PRIMARY KEY,
                executed_at INTEGER NOT NULL,
                method TEXT NOT NULL,
                item_count INTEGER NOT NULL,
                quarantined_bytes INTEGER NOT NULL,
                freed_bytes INTEGER NOT NULL,
                status TEXT NOT NULL,
                summary TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS quarantine_items (
                id TEXT PRIMARY KEY,
                batch_id TEXT NOT NULL,
                original_path TEXT NOT NULL,
                quarantine_path TEXT NOT NULL,
                name TEXT NOT NULL,
                category TEXT NOT NULL,
                risk_level TEXT NOT NULL,
                logical_bytes INTEGER NOT NULL,
                physical_bytes INTEGER NOT NULL,
                quarantined_at INTEGER NOT NULL,
                expires_at INTEGER NOT NULL,
                status TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS whitelist_paths (
                id TEXT PRIMARY KEY,
                path TEXT NOT NULL UNIQUE,
                reason TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            ",
        )?;
        Ok(())
    }

    pub fn insert_clean_batch(&self, record: &CleanHistoryRecord) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let method_str = serde_json::to_string(&record.method)?;
        conn.execute(
            "INSERT INTO clean_batches (batch_id, executed_at, method, item_count, quarantined_bytes, freed_bytes, status, summary)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                record.batch_id,
                record.executed_at,
                method_str,
                record.item_count as i64,
                record.quarantined_bytes as i64,
                record.freed_bytes as i64,
                record.status,
                record.summary,
            ],
        )?;
        Ok(())
    }

    pub fn update_batch_status(&self, batch_id: &str, status: &str) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute(
            "UPDATE clean_batches SET status = ?1 WHERE batch_id = ?2",
            params![status, batch_id],
        )?;
        Ok(())
    }

    pub fn list_clean_history(&self) -> Result<Vec<CleanHistoryRecord>, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let mut stmt = conn.prepare(
            "SELECT batch_id, executed_at, method, item_count, quarantined_bytes, freed_bytes, status, summary
             FROM clean_batches ORDER BY executed_at DESC LIMIT 200",
        )?;
        let rows = stmt.query_map([], |row| {
            let method_raw: String = row.get(2)?;
            let method: CleanupMethod =
                serde_json::from_str(&method_raw).unwrap_or(CleanupMethod::Quarantine);
            Ok(CleanHistoryRecord {
                batch_id: row.get(0)?,
                executed_at: row.get(1)?,
                method,
                item_count: row.get::<_, i64>(3)? as usize,
                quarantined_bytes: row.get::<_, i64>(4)? as u64,
                freed_bytes: row.get::<_, i64>(5)? as u64,
                status: row.get(6)?,
                summary: row.get(7)?,
            })
        })?;
        let mut list = Vec::new();
        for r in rows {
            list.push(r?);
        }
        Ok(list)
    }

    pub fn insert_quarantine_item(&self, item: &QuarantineItem) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let category_str = serde_json::to_string(&item.category)?;
        let risk_str = serde_json::to_string(&item.risk_level)?;
        conn.execute(
            "INSERT INTO quarantine_items (id, batch_id, original_path, quarantine_path, name, category, risk_level, logical_bytes, physical_bytes, quarantined_at, expires_at, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                item.id,
                item.batch_id,
                item.original_path,
                item.quarantine_path,
                item.name,
                category_str,
                risk_str,
                item.logical_bytes as i64,
                item.physical_bytes as i64,
                item.quarantined_at,
                item.expires_at,
                item.status,
            ],
        )?;
        Ok(())
    }

    pub fn list_active_quarantine(&self) -> Result<Vec<QuarantineItem>, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let mut stmt = conn.prepare(
            "SELECT id, batch_id, original_path, quarantine_path, name, category, risk_level, logical_bytes, physical_bytes, quarantined_at, expires_at, status
             FROM quarantine_items WHERE status = 'quarantined' ORDER BY quarantined_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let cat_raw: String = row.get(5)?;
            let risk_raw: String = row.get(6)?;
            let category: ScanCategory =
                serde_json::from_str(&cat_raw).unwrap_or(ScanCategory::SystemCache);
            let risk_level: RiskLevel = serde_json::from_str(&risk_raw).unwrap_or(RiskLevel::L1);
            Ok(QuarantineItem {
                id: row.get(0)?,
                batch_id: row.get(1)?,
                original_path: row.get(2)?,
                quarantine_path: row.get(3)?,
                name: row.get(4)?,
                category,
                risk_level,
                logical_bytes: row.get::<_, i64>(7)? as u64,
                physical_bytes: row.get::<_, i64>(8)? as u64,
                quarantined_at: row.get(9)?,
                expires_at: row.get(10)?,
                status: row.get(11)?,
            })
        })?;
        let mut list = Vec::new();
        for r in rows {
            list.push(r?);
        }
        Ok(list)
    }

    pub fn update_quarantine_status(&self, id: &str, status: &str) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute(
            "UPDATE quarantine_items SET status = ?1 WHERE id = ?2",
            params![status, id],
        )?;
        Ok(())
    }

    pub fn count_active_in_batch(&self, batch_id: &str) -> Result<usize, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM quarantine_items WHERE batch_id = ?1 AND status = 'quarantined'",
            params![batch_id],
            |row| row.get(0),
        )?;
        Ok(count as usize)
    }

    pub fn list_whitelist(&self) -> Result<Vec<WhitelistEntry>, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let mut stmt = conn.prepare(
            "SELECT id, path, reason, created_at FROM whitelist_paths ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(WhitelistEntry {
                id: row.get(0)?,
                path: row.get(1)?,
                reason: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;
        let mut list = Vec::new();
        for r in rows {
            list.push(r?);
        }
        Ok(list)
    }

    pub fn add_whitelist(&self, entry: &WhitelistEntry) -> Result<WhitelistEntry, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute(
            "INSERT OR IGNORE INTO whitelist_paths (id, path, reason, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![entry.id, entry.path, entry.reason, entry.created_at],
        )?;
        let mut stmt = conn.prepare(
            "SELECT id, path, reason, created_at FROM whitelist_paths WHERE path = ?1",
        )?;
        let saved = stmt.query_row(params![entry.path], |row| {
            Ok(WhitelistEntry {
                id: row.get(0)?,
                path: row.get(1)?,
                reason: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;
        Ok(saved)
    }

    pub fn remove_whitelist(&self, id: &str) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute("DELETE FROM whitelist_paths WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn get_settings(&self) -> Result<AppSettings, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let row: rusqlite::Result<String> = conn.query_row(
            "SELECT value FROM app_settings WHERE key = 'app_settings'",
            [],
            |r| r.get(0),
        );
        match row {
            Ok(raw) => Ok(serde_json::from_str(&raw)?),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(AppSettings::default()),
            Err(e) => Err(DbError::Sqlite(e)),
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<AppSettings, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let raw = serde_json::to_string(settings)?;
        conn.execute(
            "INSERT INTO app_settings (key, value) VALUES ('app_settings', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![raw],
        )?;
        Ok(settings.clone())
    }

    pub fn totals_ledger(&self) -> Result<(u64, u64), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let quarantined: i64 = conn.query_row(
            "SELECT COALESCE(SUM(physical_bytes), 0) FROM quarantine_items WHERE status = 'quarantined'",
            [],
            |r| r.get(0),
        )?;
        let freed: i64 = conn.query_row(
            "SELECT COALESCE(SUM(freed_bytes), 0) FROM clean_batches",
            [],
            |r| r.get(0),
        )?;
        Ok((quarantined.max(0) as u64, freed.max(0) as u64))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_batches_quarantine_and_settings() {
        let db = Database::open_in_memory().unwrap();
        let batch = CleanHistoryRecord {
            batch_id: "b1".into(),
            executed_at: 1000,
            method: CleanupMethod::Quarantine,
            item_count: 1,
            quarantined_bytes: 4096,
            freed_bytes: 0,
            status: "completed".into(),
            summary: "test".into(),
        };
        db.insert_clean_batch(&batch).unwrap();
        let history = db.list_clean_history().unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].freed_bytes, 0);

        let settings = AppSettings {
            theme: "light".into(),
            ..AppSettings::default()
        };
        db.save_settings(&settings).unwrap();
        assert_eq!(db.get_settings().unwrap().theme, "light");
    }
}
