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
//! Settings (study mode, wake time, sleep need, next exam, a capped sleep log,
//! telemetry opt-in) live in a single-row `settings` table until the user
//! wipes them. See [`Settings`].
//!
//! Timestamps are passed in by the caller (unix minutes) so this crate stays
//! deterministic and testable.

use lockin_core::sleep::DEBT_WINDOW_NIGHTS;
use lockin_core::{ActivityWindow, Goal};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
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
    /// Exact running sum behind `avg_score`, in memory only (rebuilt from
    /// the rounded average on load), so the average never stops moving.
    pub score_sum: u32,
    /// Days since unix epoch (local day).
    pub day: i64,
    pub avg_score: u8,
    pub active_minutes: u32,
    pub breaks_suggested: u32,
    pub breaks_taken: u32,
}

/// An exam pinned to a study day, so "days until" stays right across restarts.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StoredExam {
    /// Study day number (see `lockin_core::clock::study_day`).
    pub day: i64,
    /// Local clock hour the exam starts.
    pub start_hour: f32,
}

/// One night of logged sleep, tagged with the study day it was logged on so
/// it can expire.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LoggedNight {
    pub day: i64,
    pub hours: f32,
}

/// User preferences, persisted locally. Unknown/missing fields fall back to
/// defaults so older files keep loading.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub goal: Goal,
    /// Usual wake time, local clock hour.
    pub usual_wake_hour: f32,
    pub sleep_need_hours: f32,
    pub exam: Option<StoredExam>,
    /// Logged sleep, oldest first. Pruned to the last `DEBT_WINDOW_NIGHTS`
    /// study days by [`Settings::prune`].
    pub sleep_nights: Vec<LoggedNight>,
    /// Opt-in for anonymous bucketed metrics. Off by default.
    pub telemetry_opt_in: bool,
    /// Last study day whose metrics were handed to the telemetry sink.
    pub telemetry_last_sent_day: Option<i64>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            goal: Goal::default(),
            usual_wake_hour: 8.0,
            sleep_need_hours: 8.0,
            exam: None,
            sleep_nights: Vec::new(),
            telemetry_opt_in: false,
            telemetry_last_sent_day: None,
        }
    }
}

impl Settings {
    /// Log a night on study day `day`. Re-logging the same day replaces it.
    pub fn log_sleep(&mut self, day: i64, hours: f32) {
        self.sleep_nights.retain(|n| n.day != day);
        self.sleep_nights.push(LoggedNight { day, hours });
        self.prune(day);
    }

    /// Retention for settings: drop a past exam and sleep older than the
    /// debt window. Returns true if anything changed (caller re-saves).
    pub fn prune(&mut self, today: i64) -> bool {
        let before = (self.exam, self.sleep_nights.len());
        if self.exam.is_some_and(|e| e.day < today) {
            self.exam = None;
        }
        let oldest = today - DEBT_WINDOW_NIGHTS as i64;
        self.sleep_nights.retain(|n| n.day > oldest);
        before != (self.exam, self.sleep_nights.len())
    }
}

impl DailySummary {
    pub fn new(day: i64) -> Self {
        Self {
            score_sum: 0,
            day,
            avg_score: 0,
            active_minutes: 0,
            breaks_suggested: 0,
            breaks_taken: 0,
        }
    }

    /// Fold one minute in. The average covers active minutes only, so idle
    /// time away from the desk doesn't drag the day's score down.
    pub fn add_minute(&mut self, score: u8, active: bool) {
        if !active {
            return;
        }
        self.score_sum += u32::from(score.min(100));
        self.active_minutes += 1;
        let avg = self.score_sum as f32 / self.active_minutes as f32;
        self.avg_score = avg.round() as u8;
    }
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
    // v2
    "CREATE TABLE settings (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        settings_json TEXT NOT NULL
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

    /// Unix minutes in `[from, to)` that had any input, oldest first.
    pub fn active_minutes_between(&self, from: i64, to: i64) -> Result<Vec<i64>> {
        let mut stmt = self.conn.prepare(
            "SELECT unix_minute, window_json FROM minutes
             WHERE unix_minute >= ?1 AND unix_minute < ?2 ORDER BY unix_minute",
        )?;
        let rows = stmt.query_map(params![from, to], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (m, json) = row?;
            let w: ActivityWindow = serde_json::from_str(&json)?;
            if w.active_secs > 0 {
                out.push(m);
            }
        }
        Ok(out)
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
            let avg_score: u8 = r.get(1)?;
            let active_minutes: u32 = r.get(2)?;
            Ok(DailySummary {
                score_sum: u32::from(avg_score) * active_minutes,
                day: r.get(0)?,
                avg_score,
                active_minutes,
                breaks_suggested: r.get(3)?,
                breaks_taken: r.get(4)?,
            })
        })?;
        Ok(rows.next().transpose()?)
    }

    /// Saved settings, or defaults if none were saved yet.
    pub fn settings(&self) -> Result<Settings> {
        let json: Option<String> = self
            .conn
            .query_row("SELECT settings_json FROM settings WHERE id = 1", [], |r| {
                r.get(0)
            })
            .optional()?;
        Ok(match json {
            Some(j) => serde_json::from_str(&j)?,
            None => Settings::default(),
        })
    }

    pub fn put_settings(&self, s: &Settings) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO settings (id, settings_json) VALUES (1, ?1)",
            params![serde_json::to_string(s)?],
        )?;
        Ok(())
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
        self.conn.execute_batch(
            "DELETE FROM minutes; DELETE FROM daily; DELETE FROM settings; VACUUM;",
        )?;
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
    fn lists_only_active_minutes() {
        let s = Store::open_in_memory().unwrap();
        s.put_minute(5, &ActivityWindow::IDLE).unwrap();
        let busy = ActivityWindow {
            active_secs: 10,
            ..ActivityWindow::IDLE
        };
        s.put_minute(6, &busy).unwrap();
        assert_eq!(s.active_minutes_between(0, 10).unwrap(), vec![6]);
    }

    #[test]
    fn purge_respects_retention() {
        let s = Store::open_in_memory().unwrap();
        let now = 1_000_000;
        s.put_minute(now - 49 * 60, &ActivityWindow::IDLE).unwrap(); // too old
        s.put_minute(now - 60, &ActivityWindow::IDLE).unwrap(); // keep
        let today = now / 1440;
        let mk = |day| DailySummary {
            score_sum: 50,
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
        s.put_daily(&DailySummary::new(3)).unwrap();
        s.put_settings(&Settings {
            telemetry_opt_in: true,
            ..Settings::default()
        })
        .unwrap();
        s.wipe().unwrap();
        assert!(s.minutes_between(0, 10).unwrap().is_empty());
        assert!(s.daily(3).unwrap().is_none());
        assert_eq!(s.settings().unwrap(), Settings::default());
    }

    #[test]
    fn daily_average_ignores_idle_minutes() {
        let mut d = DailySummary::new(1);
        d.add_minute(80, true);
        d.add_minute(0, false);
        d.add_minute(60, true);
        assert_eq!(d.avg_score, 70);
        assert_eq!(d.active_minutes, 2);
    }

    #[test]
    fn settings_roundtrip_and_default() {
        let s = Store::open_in_memory().unwrap();
        assert_eq!(s.settings().unwrap(), Settings::default());
        let mut want = Settings {
            goal: Goal::Memorize,
            usual_wake_hour: 7.5,
            exam: Some(StoredExam {
                day: 20_800,
                start_hour: 9.0,
            }),
            ..Settings::default()
        };
        want.log_sleep(20_798, 6.5);
        s.put_settings(&want).unwrap();
        assert_eq!(s.settings().unwrap(), want);
    }

    #[test]
    fn sleep_log_expires_by_day() {
        let mut st = Settings::default();
        for day in 0..20 {
            st.log_sleep(day, day as f32 / 4.0);
        }
        assert_eq!(st.sleep_nights.len(), DEBT_WINDOW_NIGHTS);
        assert_eq!(st.sleep_nights.last().map(|n| n.hours), Some(19.0 / 4.0));
        // Re-logging today replaces, doesn't duplicate.
        st.log_sleep(19, 7.0);
        assert_eq!(st.sleep_nights.len(), DEBT_WINDOW_NIGHTS);
        // Untouched for weeks: everything ages out.
        assert!(st.prune(60));
        assert!(st.sleep_nights.is_empty());
    }

    #[test]
    fn past_exam_is_pruned() {
        let mut st = Settings {
            exam: Some(StoredExam {
                day: 10,
                start_hour: 9.0,
            }),
            ..Settings::default()
        };
        assert!(!st.prune(10));
        assert!(st.exam.is_some());
        assert!(st.prune(11));
        assert!(st.exam.is_none());
    }

    #[test]
    fn daily_average_tracks_true_mean() {
        let mut d = DailySummary::new(1);
        for i in 0..300 {
            d.add_minute(if i % 2 == 0 { 40 } else { 90 }, true);
        }
        assert_eq!(d.avg_score, 65);
        // Late in the day a run of high scores still moves the average.
        for _ in 0..100 {
            d.add_minute(100, true);
        }
        assert!(d.avg_score >= 73, "avg {}", d.avg_score);
    }

    #[test]
    fn idle_only_day_keeps_zero_average() {
        let mut d = DailySummary::new(1);
        d.add_minute(90, false);
        assert_eq!((d.avg_score, d.active_minutes), (0, 0));
    }

    #[test]
    fn old_settings_json_still_loads() {
        let s = Store::open_in_memory().unwrap();
        s.conn
            .execute(
                "INSERT INTO settings VALUES (1, '{\"goal\":\"writing\"}')",
                [],
            )
            .unwrap();
        let got = s.settings().unwrap();
        assert_eq!(got.goal, Goal::Writing);
        assert_eq!(got.usual_wake_hour, 8.0);
    }
}
