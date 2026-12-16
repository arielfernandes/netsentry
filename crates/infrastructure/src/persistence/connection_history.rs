use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use netsentry_application::dto::{EndpointView, HistorySnapshot};
use rusqlite::{Connection, params};

const CONTACT_RETENTION_SECS: i64 = 7 * 24 * 3600;
const BEACON_MIN_CONTACTS: usize = 4;
const BEACON_MIN_PERIOD_SECS: f64 = 20.0;
const BEACON_MAX_JITTER: f64 = 0.25;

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

    pub fn record(&self, present: &[ConnectionRecord], new_contacts: &[ConnectionRecord]) {
        let Some(conn) = self.conn.as_ref() else {
            return;
        };
        let now = unix_now();
        let _ = conn.execute_batch("BEGIN");
        for r in present {
            let _ = conn.execute(
                "INSERT INTO endpoints(process, remote_ip, remote_port, country, first_seen, last_seen, hits)
                 VALUES(?1, ?2, ?3, ?4, ?5, ?5, 1)
                 ON CONFLICT(process, remote_ip, remote_port) DO UPDATE SET
                   last_seen = ?5, hits = hits + 1, country = COALESCE(?4, country)",
                params![r.process, r.remote_ip, r.remote_port, r.country, now],
            );
        }
        for r in new_contacts {
            let _ = conn.execute(
                "INSERT INTO contacts(process, remote_ip, remote_port, ts) VALUES(?1, ?2, ?3, ?4)",
                params![r.process, r.remote_ip, r.remote_port, now],
            );
        }
        let _ = conn.execute(
            "DELETE FROM contacts WHERE ts < ?1",
            params![now - CONTACT_RETENTION_SECS],
        );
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
                contacts: 0,
                beacon_period_secs: None,
                first_seen_unix: row.get::<_, i64>(5)? as u64,
                last_seen_unix: row.get::<_, i64>(6)? as u64,
            })
        });
        let mut endpoints: Vec<EndpointView> = match rows {
            Ok(iter) => iter.filter_map(Result::ok).collect(),
            Err(_) => Vec::new(),
        };
        for e in &mut endpoints {
            let timestamps = self.contact_times(conn, &e.process, &e.remote_ip, e.remote_port);
            e.contacts = timestamps.len() as u64;
            e.beacon_period_secs = beacon_period(&timestamps);
        }
        HistorySnapshot { endpoints }
    }

    fn contact_times(
        &self,
        conn: &Connection,
        process: &str,
        remote_ip: &str,
        remote_port: u16,
    ) -> Vec<i64> {
        let Ok(mut stmt) = conn.prepare(
            "SELECT ts FROM contacts WHERE process = ?1 AND remote_ip = ?2 AND remote_port = ?3 ORDER BY ts",
        ) else {
            return Vec::new();
        };
        let rows = stmt.query_map(params![process, remote_ip, remote_port], |row| {
            row.get::<_, i64>(0)
        });
        match rows {
            Ok(iter) => iter.filter_map(Result::ok).collect(),
            Err(_) => Vec::new(),
        }
    }
}

fn beacon_period(timestamps: &[i64]) -> Option<u64> {
    if timestamps.len() < BEACON_MIN_CONTACTS {
        return None;
    }
    let intervals: Vec<f64> = timestamps
        .windows(2)
        .map(|w| (w[1] - w[0]) as f64)
        .collect();
    let mean = intervals.iter().sum::<f64>() / intervals.len() as f64;
    if mean < BEACON_MIN_PERIOD_SECS {
        return None;
    }
    let variance =
        intervals.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / intervals.len() as f64;
    let coeff_variation = variance.sqrt() / mean;
    if coeff_variation <= BEACON_MAX_JITTER {
        Some(mean.round() as u64)
    } else {
        None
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
        );
        CREATE TABLE IF NOT EXISTS contacts(
            id INTEGER PRIMARY KEY,
            process TEXT NOT NULL,
            remote_ip TEXT NOT NULL,
            remote_port INTEGER NOT NULL,
            ts INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_contacts_endpoint
            ON contacts(process, remote_ip, remote_port);",
    )
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_regular_intervals_as_beaconing() {
        let timestamps = vec![0, 60, 121, 179, 240];
        assert_eq!(beacon_period(&timestamps), Some(60));
    }

    #[test]
    fn ignores_irregular_intervals() {
        let timestamps = vec![0, 61, 400, 410, 900];
        assert_eq!(beacon_period(&timestamps), None);
    }

    #[test]
    fn ignores_too_few_contacts() {
        let timestamps = vec![0, 60, 120];
        assert_eq!(beacon_period(&timestamps), None);
    }
}
