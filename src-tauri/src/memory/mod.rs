use crate::utils::JarvisError;
use chrono::Utc;
use parking_lot::Mutex;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryItem {
    pub id: String,
    pub category: String, // "preference" | "shortcut" | "frequent_app" | "context"
    pub key: String,
    pub value: String,
    pub updated_at: String,
}

pub struct MemoryStore {
    conn: Mutex<Connection>,
}

impl MemoryStore {
    pub fn new(app_dir: PathBuf) -> Result<Self, JarvisError> {
        let _ = std::fs::create_dir_all(&app_dir);
        let db_path = app_dir.join("jarvis_memory.db");
        let conn = Connection::open(db_path)
            .map_err(|e| JarvisError::System(format!("SQLite open failed: {e}")))?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS memory_items (
                id TEXT PRIMARY KEY,
                category TEXT NOT NULL,
                key TEXT NOT NULL,
                value TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE UNIQUE INDEX IF NOT EXISTS idx_cat_key ON memory_items(category, key);",
        )
        .map_err(|e| JarvisError::System(format!("SQLite schema init failed: {e}")))?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn upsert(&self, category: &str, key: &str, value: &str) -> Result<MemoryItem, JarvisError> {
        let lower_key = key.to_lowercase();
        if lower_key.contains("password") || lower_key.contains("token") || lower_key.contains("secret") {
            return Err(JarvisError::BlockedAction(
                "Sensitive credentials must not be stored in SQLite memory; use Credential Vault".into(),
            ));
        }

        let item = MemoryItem {
            id: uuid::Uuid::new_v4().to_string(),
            category: category.to_string(),
            key: key.to_string(),
            value: value.to_string(),
            updated_at: Utc::now().to_rfc3339(),
        };

        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO memory_items (id, category, key, value, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(category, key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![item.id, item.category, item.key, item.value, item.updated_at],
        )
        .map_err(|e| JarvisError::System(format!("Memory upsert failed: {e}")))?;

        Ok(item)
    }

    pub fn list(&self) -> Result<Vec<MemoryItem>, JarvisError> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare("SELECT id, category, key, value, updated_at FROM memory_items ORDER BY updated_at DESC LIMIT 200")
            .map_err(|e| JarvisError::System(e.to_string()))?;

        let rows = stmt
            .query_map([], |row| {
                Ok(MemoryItem {
                    id: row.get(0)?,
                    category: row.get(1)?,
                    key: row.get(2)?,
                    value: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            })
            .map_err(|e| JarvisError::System(e.to_string()))?;

        let mut items = Vec::new();
        for r in rows {
            if let Ok(item) = r {
                items.push(item);
            }
        }
        Ok(items)
    }

    pub fn delete(&self, id: &str) -> Result<(), JarvisError> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM memory_items WHERE id = ?1", params![id])
            .map_err(|e| JarvisError::System(e.to_string()))?;
        Ok(())
    }

    pub fn clear_all(&self) -> Result<(), JarvisError> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM memory_items", [])
            .map_err(|e| JarvisError::System(e.to_string()))?;
        Ok(())
    }

    pub fn export_json(&self) -> Result<String, JarvisError> {
        let items = self.list()?;
        serde_json::to_string_pretty(&items).map_err(|e| JarvisError::System(e.to_string()))
    }

    pub fn import_json(&self, json_str: &str) -> Result<usize, JarvisError> {
        let items: Vec<MemoryItem> = serde_json::from_str(json_str)
            .map_err(|e| JarvisError::Validation(format!("Invalid memory JSON: {e}")))?;
        let mut count = 0;
        for item in items {
            if self.upsert(&item.category, &item.key, &item.value).is_ok() {
                count += 1;
            }
        }
        Ok(count)
    }
}
