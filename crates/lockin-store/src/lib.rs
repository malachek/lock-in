//! # lockin-store
//!
//! Local-only persistence. Stores **only** content-free [`ActivityWindow`]
//! aggregates and daily summaries, and deletes them on a short retention
//! schedule. The database lives in the OS app-data dir and never syncs.
//!
//! Retention defaults (see `docs/privacy/data-inventory.md`):
//! * per-minute aggregates: **48 hours**
//! * daily summaries: **30 days**
//!
//! Timestamps are passed in by the caller (unix minutes) so this crate stays
//! deterministic and testable.

use lockin_core::ActivityWindow;
use rusqlite::{params, Connection};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("serde: {0}")]
    Serde(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, StoreError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retention {
    pub minutes_keep_hours: i64,
    pub daily_keep_days: i64,
}

impl Default for Retention {
    fn default() -> Self {
        Self {
            minutes_keep_hours: 48,
            daily_keep_days: 30,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DailySummary {
    /// Days since unix epoch (local day).
    pub day: i64,
    pub avg_score: u8,
    pub active_minutes: u32,
    pub breaks_suggested: u32,
    pub breaks_taken: u32,
}

pub struct Store {
    conn: Connection,
    pub retention: Retention,
}

const MIGRATIONS: &[&str] = &[
    // v1
    "CREATE TABLE minutes (
        unix_minute INTEGER PRIMARY KEY,
        window_json TEXT NOT NULL
     );
     CREATE TABLE daily (
        day INTEGER PRIMARY KEY,
        avg_score INTEGER NOT NULL,
        active_minutes INTEGER NOT NULL,
        breaks_suggested INTEGER NOT NULL,
        breaks_taken INTEGER NOT NULL
     );",
];

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        // Secure delete overwrites freed pages so purged rows aren't recoverable.
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA secure_delete=ON;")?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
            conn.execute_batch(sql)?;
            conn.pragma_update(None, "user_version", (i + 1) as i64)?;
        }
        Ok(Self {
            conn,
            retention: Retention::default(),
        })
    }

    pub fn put_minute(&self, unix_minute: i64, w: &ActivityWindow) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO minutes (unix_minute, window_json) VALUES (?1, ?2)",
            params![unix_minute, serde_json::to_string(w)?],
        )?;
        Ok(())
    }

    /// Minutes in `[from, to)`, oldest first.
    pub fn minutes_between(&self, from: i64, to: i64) -> Result<Vec<ActivityWindow>> {
        let mut stmt = self.conn.prepare(
            "SELECT window_json FROM minutes WHERE unix_minute >= ?1 AND unix_minute < ?2
             ORDER BY unix_minute",
        )?;
        let rows = stmt.query_map(params![from, to], |r| r.get::<_, String>(0))?;
        rows.map(|r| Ok(serde_json::from_str(&r?)?)).collect()
    }

    pub fn put_daily(&self, d: &DailySummary) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO daily VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                d.day,
                d.avg_score,
                d.active_minutes,
                d.breaks_suggested,
                d.breaks_taken
            ],
        )?;
        Ok(())
    }

    pub fn daily(&self, day: i64) -> Result<Option<DailySummary>> {
        let mut stmt = self.conn.prepare("SELECT * FROM daily WHERE day = ?1")?;
        let mut rows = stmt.query_map(params![day], |r| {
            Ok(DailySummary {
                day: r.get(0)?,
                avg_score: r.get(1)?,
                active_minutes: r.get(2)?,
                breaks_suggested: r.get(3)?,
                breaks_taken: r.get(4)?,
            })
        })?;
        Ok(rows.next().transpose()?)
    }

    /// Delete everything older than the retention window. Call on startup and
    /// hourly. Returns (minutes_deleted, days_deleted).
    pub fn purge(&self, now_unix_minute: i64) -> Result<(usize, usize)> {
        let min_cutoff = now_unix_minute - self.retention.minutes_keep_hours * 60;
        let day_cutoff = now_unix_minute / (60 * 24) - self.retention.daily_keep_days;
        let m = self
            .conn
            .execute("DELETE FROM minutes WHERE unix_minute < ?1", [min_cutoff])?;
        let d = self
            .conn
            .execute("DELETE FROM daily WHERE day < ?1", [day_cutoff])?;
        Ok((m, d))
    }

    /// User-initiated "delete all my data".
    pub fn wipe(&self) -> Result<()> {
        self.conn
            .execute_batch("DELETE FROM minutes; DELETE FROM daily; VACUUM;")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_minutes() {
        let s = Store::open_in_memory().unwrap();
        s.put_minute(100, &ActivityWindow::IDLE).unwrap();
        s.put_minute(
            101,
            &ActivityWindow {
                active_secs: 30,
                ..ActivityWindow::IDLE
            },
        )
        .unwrap();
        let v = s.minutes_between(100, 102).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[1].active_secs, 30);
    }

    #[test]
    fn purge_respects_retention() {
        let s = Store::open_in_memory().unwrap();
        let now = 1_000_000;
        s.put_minute(now - 49 * 60, &ActivityWindow::IDLE).unwrap(); // too old
        s.put_minute(now - 60, &ActivityWindow::IDLE).unwrap(); // keep
        let today = now / 1440;
        let mk = |day| DailySummary {
            day,
            avg_score: 50,
            active_minutes: 1,
            breaks_suggested: 0,
            breaks_taken: 0,
        };
        s.put_daily(&mk(today - 31)).unwrap();
        s.put_daily(&mk(today)).unwrap();
        assert_eq!(s.purge(now).unwrap(), (1, 1));
        assert_eq!(s.minutes_between(0, now).unwrap().len(), 1);
        assert!(s.daily(today).unwrap().is_some());
    }

    #[test]
    fn wipe_removes_everything() {
        let s = Store::open_in_memory().unwrap();
        s.put_minute(1, &ActivityWindow::IDLE).unwrap();
        s.wipe().unwrap();
        assert!(s.minutes_between(0, 10).unwrap().is_empty());
    }
}
