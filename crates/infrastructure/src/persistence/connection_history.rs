use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use netsentry_application::dto::{EndpointView, HistorySnapshot};
use rusqlite::{Connection, params};

pub struct ConnectionRecord {
    pub process: String,
    pub remote_ip: String,
    pub remote_port: u16,
    pub country: Option<String>,
}

pub struct ConnectionHistory {
    conn: Option<Connection>,
}

impl ConnectionHistory {
    pub fn open(path: &Path) -> Self {
        let conn = Connection::open(path).ok().filter(|c| init(c).is_ok());
        Self { conn }
    }

    pub fn record(&self, records: &[ConnectionRecord]) {
        let Some(conn) = self.conn.as_ref() else {
            return;
        };
        if records.is_empty() {
            return;
        }
        let now = unix_now();
        let _ = conn.execute_batch("BEGIN");
        for r in records {
            let _ = conn.execute(
                "INSERT INTO endpoints(process, remote_ip, remote_port, country, first_seen, last_seen, hits)
                 VALUES(?1, ?2, ?3, ?4, ?5, ?5, 1)
                 ON CONFLICT(process, remote_ip, remote_port) DO UPDATE SET
                   last_seen = ?5, hits = hits + 1, country = COALESCE(?4, country)",
                params![r.process, r.remote_ip, r.remote_port, r.country, now],
            );
        }
        let _ = conn.execute_batch("COMMIT");
    }

    pub fn snapshot(&self, limit: u32) -> HistorySnapshot {
        let Some(conn) = self.conn.as_ref() else {
            return HistorySnapshot::default();
        };
        let Ok(mut stmt) = conn.prepare(
            "SELECT process, remote_ip, remote_port, country, hits, first_seen, last_seen
             FROM endpoints ORDER BY last_seen DESC LIMIT ?1",
        ) else {
            return HistorySnapshot::default();
        };
        let rows = stmt.query_map(params![limit], |row| {
            Ok(EndpointView {
                process: row.get(0)?,
                remote_ip: row.get(1)?,
                remote_port: row.get::<_, i64>(2)? as u16,
                country: row.get(3)?,
                hits: row.get::<_, i64>(4)? as u64,
                first_seen_unix: row.get::<_, i64>(5)? as u64,
                last_seen_unix: row.get::<_, i64>(6)? as u64,
            })
        });
        let endpoints = match rows {
            Ok(iter) => iter.filter_map(Result::ok).collect(),
            Err(_) => Vec::new(),
        };
        HistorySnapshot { endpoints }
    }
}

fn init(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS endpoints(
            process TEXT NOT NULL,
            remote_ip TEXT NOT NULL,
            remote_port INTEGER NOT NULL,
            country TEXT,
            first_seen INTEGER NOT NULL,
            last_seen INTEGER NOT NULL,
            hits INTEGER NOT NULL,
            PRIMARY KEY(process, remote_ip, remote_port)
        )",
    )
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
