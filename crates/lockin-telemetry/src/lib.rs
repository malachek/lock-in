//! # lockin-telemetry
//!
//! The **only** data that may leave the device. Rules (enforced by tests):
//!
//! 1. Opt-in. Default sink is [`NoopSink`].
//! 2. No identifiers: no user/device/install id, no IP logging server-side.
//! 3. No content: no app names, titles, URLs, free text.
//! 4. Coarse buckets only (k-anonymity friendly), no exact timestamps.
//! 5. Every field is on an explicit allowlist ([`ALLOWED_FIELDS`]).
//!
//! The payload helps tune engine defaults (e.g. "do Memorize-mode students who take
//! wakeful-rest breaks score higher later in the day?").

use lockin_core::Goal;
use serde::Serialize;

pub const SCHEMA_VERSION: u8 = 1;

/// Major.minor of this build, e.g. "0.1". Patch is dropped on purpose.
pub const APP_VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION_MAJOR"),
    ".",
    env!("CARGO_PKG_VERSION_MINOR")
);

/// Allowlist of serialised field names. Changing this requires a privacy ADR.
pub const ALLOWED_FIELDS: &[&str] = &[
    "schema",
    "app_version",
    "os_family",
    "goal",
    "score_decile",
    "active_hours_bucket",
    "breaks_suggested_bucket",
    "break_acceptance_pct_bucket",
    "sleep_debt_bucket",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OsFamily {
    Macos,
    Windows,
    Linux,
}

impl OsFamily {
    /// The OS this build targets.
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Macos
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::Linux
        }
    }
}

/// One anonymous daily record.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AnonymousDailyMetrics {
    pub schema: u8,
    /// Major.minor only, e.g. "0.1".
    pub app_version: &'static str,
    pub os_family: OsFamily,
    pub goal: Goal,
    /// 0..=9
    pub score_decile: u8,
    /// Half-hour buckets, capped at 12 h.
    pub active_hours_bucket: f32,
    /// 0, 1-2, 3-5, 6-10, 11+  → 0..=4
    pub breaks_suggested_bucket: u8,
    /// Rounded to nearest 20 %.
    pub break_acceptance_pct_bucket: u8,
    /// Whole hours, capped at 10.
    pub sleep_debt_bucket: u8,
}

/// Exact local values, *never* sent. Converted with [`AnonymousDailyMetrics::from_exact`].
#[derive(Debug, Clone, Copy)]
pub struct ExactDay {
    pub goal: Goal,
    pub avg_score: u8,
    pub active_minutes: u32,
    pub breaks_suggested: u32,
    pub breaks_taken: u32,
    pub sleep_debt_hours: f32,
}

impl AnonymousDailyMetrics {
    pub fn from_exact(d: ExactDay, app_version: &'static str, os_family: OsFamily) -> Self {
        let acceptance = (d.breaks_taken.min(d.breaks_suggested) * 100)
            .checked_div(d.breaks_suggested)
            .unwrap_or(0) as u8;
        Self {
            schema: SCHEMA_VERSION,
            app_version,
            os_family,
            goal: d.goal,
            score_decile: (d.avg_score.min(99)) / 10,
            active_hours_bucket: ((d.active_minutes.min(720) as f32 / 30.0).floor()) / 2.0,
            breaks_suggested_bucket: match d.breaks_suggested {
                0 => 0,
                1..=2 => 1,
                3..=5 => 2,
                6..=10 => 3,
                _ => 4,
            },
            break_acceptance_pct_bucket: ((f32::from(acceptance) / 20.0).round() as u8) * 20,
            sleep_debt_bucket: d.sleep_debt_hours.clamp(0.0, 10.0).floor() as u8,
        }
    }
}

/// Whether a finished study `day` should be handed to the sink: only after
/// opt-in, once per day, and only for days with some studying in them.
pub fn should_send(
    opt_in: bool,
    last_sent_day: Option<i64>,
    day: i64,
    active_minutes: u32,
) -> bool {
    opt_in && active_minutes > 0 && last_sent_day.is_none_or(|last| day > last)
}

/// Where metrics go. The app wires an HTTPS sink only after explicit opt-in.
pub trait TelemetrySink {
    fn send(&mut self, m: &AnonymousDailyMetrics);
}

/// Default sink: drops everything. Used until the user opts in *and* a
/// collection endpoint exists (see roadmap v0.4).
#[derive(Debug, Default)]
pub struct NoopSink;

impl TelemetrySink for NoopSink {
    fn send(&mut self, _m: &AnonymousDailyMetrics) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> AnonymousDailyMetrics {
        AnonymousDailyMetrics::from_exact(
            ExactDay {
                goal: Goal::Memorize,
                avg_score: 73,
                active_minutes: 287,
                breaks_suggested: 7,
                breaks_taken: 5,
                sleep_debt_hours: 3.7,
            },
            "0.1",
            OsFamily::Macos,
        )
    }

    #[test]
    fn payload_fields_are_allowlisted() {
        let v = serde_json::to_value(sample()).unwrap();
        for k in v.as_object().unwrap().keys() {
            assert!(
                ALLOWED_FIELDS.contains(&k.as_str()),
                "field {k} not allowlisted"
            );
        }
    }

    #[test]
    fn values_are_bucketed() {
        let m = sample();
        assert_eq!(m.score_decile, 7);
        assert_eq!(m.active_hours_bucket, 4.5);
        assert_eq!(m.breaks_suggested_bucket, 3);
        assert_eq!(m.break_acceptance_pct_bucket, 80);
        assert_eq!(m.sleep_debt_bucket, 3);
    }

    #[test]
    fn sends_once_per_day_only_after_opt_in() {
        assert!(!should_send(false, None, 10, 60));
        assert!(!should_send(true, None, 10, 0));
        assert!(should_send(true, None, 10, 60));
        assert!(should_send(true, Some(9), 10, 60));
        assert!(!should_send(true, Some(10), 10, 60));
    }

    #[test]
    fn version_is_major_minor_only() {
        assert_eq!(APP_VERSION.split('.').count(), 2);
    }

    #[test]
    fn no_free_text_fields() {
        let v = serde_json::to_value(sample()).unwrap();
        for (k, val) in v.as_object().unwrap() {
            if let Some(s) = val.as_str() {
                assert!(s.len() <= 12, "{k} looks like free text: {s}");
            }
        }
    }
}
