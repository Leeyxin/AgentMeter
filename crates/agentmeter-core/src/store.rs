use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::Result;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::models::{DashboardSnapshot, ProviderSettings};

/// Paired remote desktop node stored on Android (or secondary desktop) clients.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairedNode {
    pub id: String,
    pub label: String,
    /// Base URL such as `http://192.168.1.24:48712` or `http://100.84.12.5:48712` (Tailscale).
    pub endpoint_url: String,
    /// Pairing bearer token (stored locally on client; never synced externally).
    pub token: String,
    pub transport: String,
    pub last_seen_at: Option<DateTime<Utc>>,
}

/// Lightweight local SQLite store for settings, cached snapshots, and paired nodes.
/// Strictly stores allowlisted telemetry summaries — never raw prompts or provider passwords.
pub struct LocalStore {
    conn: Mutex<Connection>,
}

impl LocalStore {
    pub fn open(db_path: &Path) -> Result<Self> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(db_path)?;
        let store = Self {
            conn: Mutex::new(conn),
        };
        store.migrate()?;
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let store = Self {
            conn: Mutex::new(conn),
        };
        store.migrate()?;
        Ok(store)
    }

    pub fn default_db_path() -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("AgentMeter")
            .join("agentmeter.db")
    }

    fn migrate(&self) -> Result<()> {
        let conn = self.conn.lock().expect("sqlite lock poisoned");
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS kv_state (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS snapshot_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                node_id TEXT NOT NULL,
                generated_at TEXT NOT NULL,
                payload_json TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS paired_nodes (
                id TEXT PRIMARY KEY,
                label TEXT NOT NULL,
                endpoint_url TEXT NOT NULL,
                token TEXT NOT NULL,
                transport TEXT NOT NULL,
                last_seen_at TEXT
            );
            "#,
        )?;
        Ok(())
    }

    pub fn get_or_create_node_id(&self) -> Result<String> {
        if let Some(existing) = self.get_kv("node_id")? {
            return Ok(existing);
        }
        let id = uuid::Uuid::new_v4().to_string();
        self.set_kv("node_id", &id)?;
        Ok(id)
    }

    pub fn get_or_create_pairing_token(&self) -> Result<String> {
        if let Some(existing) = self.get_kv("pairing_token")? {
            return Ok(existing);
        }
        let token = format!(
            "am_{}{}",
            uuid::Uuid::new_v4().simple(),
            uuid::Uuid::new_v4().simple()
        );
        self.set_kv("pairing_token", &token)?;
        Ok(token)
    }

    pub fn rotate_pairing_token(&self) -> Result<String> {
        let token = format!(
            "am_{}{}",
            uuid::Uuid::new_v4().simple(),
            uuid::Uuid::new_v4().simple()
        );
        self.set_kv("pairing_token", &token)?;
        Ok(token)
    }

    pub fn load_settings(&self) -> Result<ProviderSettings> {
        match self.get_kv("provider_settings")? {
            Some(raw) => Ok(serde_json::from_str(&raw).unwrap_or_default()),
            None => Ok(ProviderSettings::default()),
        }
    }

    pub fn save_settings(&self, settings: &ProviderSettings) -> Result<()> {
        let raw = serde_json::to_string(settings)?;
        self.set_kv("provider_settings", &raw)
    }

    pub fn save_snapshot(&self, snapshot: &DashboardSnapshot) -> Result<()> {
        let conn = self.conn.lock().expect("sqlite lock poisoned");
        let payload = serde_json::to_string(snapshot)?;
        conn.execute(
            "INSERT INTO snapshot_history (node_id, generated_at, payload_json) VALUES (?1, ?2, ?3)",
            params![snapshot.node.node_id, snapshot.generated_at.to_rfc3339(), payload],
        )?;
        // Keep last 200 snapshots to cap local disk footprint.
        conn.execute(
            "DELETE FROM snapshot_history WHERE id NOT IN (SELECT id FROM snapshot_history ORDER BY id DESC LIMIT 200)",
            [],
        )?;
        Ok(())
    }

    pub fn latest_snapshot(&self) -> Result<Option<DashboardSnapshot>> {
        let conn = self.conn.lock().expect("sqlite lock poisoned");
        let raw: Option<String> = conn
            .query_row(
                "SELECT payload_json FROM snapshot_history ORDER BY id DESC LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        match raw {
            Some(json) => Ok(Some(serde_json::from_str(&json)?)),
            None => Ok(None),
        }
    }

    pub fn recent_snapshots(&self, limit: usize) -> Result<Vec<DashboardSnapshot>> {
        let conn = self.conn.lock().expect("sqlite lock poisoned");
        let mut stmt = conn.prepare(
            "SELECT payload_json FROM snapshot_history ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for r in rows.flatten() {
            if let Ok(snap) = serde_json::from_str::<DashboardSnapshot>(&r) {
                out.push(snap);
            }
        }
        Ok(out)
    }

    pub fn list_paired_nodes(&self) -> Result<Vec<PairedNode>> {
        let conn = self.conn.lock().expect("sqlite lock poisoned");
        let mut stmt = conn.prepare(
            "SELECT id, label, endpoint_url, token, transport, last_seen_at FROM paired_nodes ORDER BY label ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let last_seen_raw: Option<String> = row.get(5)?;
            let last_seen_at = last_seen_raw
                .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
                .map(|dt| dt.with_timezone(&Utc));
            Ok(PairedNode {
                id: row.get(0)?,
                label: row.get(1)?,
                endpoint_url: row.get(2)?,
                token: row.get(3)?,
                transport: row.get(4)?,
                last_seen_at,
            })
        })?;

        let mut nodes = Vec::new();
        for r in rows {
            nodes.push(r?);
        }
        Ok(nodes)
    }

    pub fn upsert_paired_node(&self, node: &PairedNode) -> Result<()> {
        let conn = self.conn.lock().expect("sqlite lock poisoned");
        conn.execute(
            r#"
            INSERT INTO paired_nodes (id, label, endpoint_url, token, transport, last_seen_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ON CONFLICT(id) DO UPDATE SET
                label = excluded.label,
                endpoint_url = excluded.endpoint_url,
                token = excluded.token,
                transport = excluded.transport,
                last_seen_at = excluded.last_seen_at
            "#,
            params![
                node.id,
                node.label,
                node.endpoint_url,
                node.token,
                node.transport,
                node.last_seen_at.map(|d| d.to_rfc3339())
            ],
        )?;
        Ok(())
    }

    pub fn remove_paired_node(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().expect("sqlite lock poisoned");
        conn.execute("DELETE FROM paired_nodes WHERE id = ?1", params![id])?;
        Ok(())
    }

    fn get_kv(&self, key: &str) -> Result<Option<String>> {
        let conn = self.conn.lock().expect("sqlite lock poisoned");
        let val = conn
            .query_row(
                "SELECT value FROM kv_state WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()?;
        Ok(val)
    }

    fn set_kv(&self, key: &str, value: &str) -> Result<()> {
        let conn = self.conn.lock().expect("sqlite lock poisoned");
        conn.execute(
            r#"
            INSERT INTO kv_state (key, value, updated_at)
            VALUES (?1, ?2, ?3)
            ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at
            "#,
            params![key, value, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_settings_and_paired_nodes() {
        let store = LocalStore::open_in_memory().unwrap();
        let mut settings = ProviderSettings::default();
        settings.codex_enabled = false;
        store.save_settings(&settings).unwrap();
        let loaded = store.load_settings().unwrap();
        assert!(!loaded.codex_enabled);

        let node = PairedNode {
            id: "mac-mini".to_string(),
            label: "Mac Mini (LAN)".to_string(),
            endpoint_url: "http://192.168.1.10:48712".to_string(),
            token: "am_test_token".to_string(),
            transport: "lan".to_string(),
            last_seen_at: Some(Utc::now()),
        };
        store.upsert_paired_node(&node).unwrap();
        let nodes = store.list_paired_nodes().unwrap();
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].id, "mac-mini");
    }
}
