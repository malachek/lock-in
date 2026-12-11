//! Local clock math. Pure: the shell reads the OS clock and UTC offset and
//! passes them in, so everything here is deterministic and testable.
//!
//! "Study day" follows [`DAY_ROLLOVER_H`](crate::study::DAY_ROLLOVER_H): a
//! session at 1 AM still belongs to the previous evening, because that is how
//! students live and how the sleep cutoff already reasons.

use crate::study::DAY_ROLLOVER_H;

pub const MINUTES_PER_DAY: i64 = 24 * 60;

/// Hours within this window *before* the usual wake time are read as "woke up
/// early", not "awake for ~22 h". A guess (tunable), not a literature value.
pub const EARLY_WAKE_WINDOW_H: f32 = 2.0;

/// Minutes since the epoch on the local wall clock.
pub fn local_minute(unix_minute: i64, utc_offset_min: i32) -> i64 {
    unix_minute + i64::from(utc_offset_min)
}

/// Local clock hour, `0.0..24.0`.
pub fn clock_hour(unix_minute: i64, utc_offset_min: i32) -> f32 {
    local_minute(unix_minute, utc_offset_min).rem_euclid(MINUTES_PER_DAY) as f32 / 60.0
}

/// Local calendar day number (days since 1970-01-01 on the local clock).
pub fn local_day(unix_minute: i64, utc_offset_min: i32) -> i64 {
    local_minute(unix_minute, utc_offset_min).div_euclid(MINUTES_PER_DAY)
}

/// Study day number: like [`local_day`], but the small hours (before
/// [`DAY_ROLLOVER_H`]) count towards the previous day.
pub fn study_day(unix_minute: i64, utc_offset_min: i32) -> i64 {
    let shift = (DAY_ROLLOVER_H * 60.0) as i64;
    (local_minute(unix_minute, utc_offset_min) - shift).div_euclid(MINUTES_PER_DAY)
}

/// This long with no input (or the app closed) is read as sleep. A guess
/// (tunable): long enough to skip lectures and dinner, short enough to catch
/// a real night.
pub const SLEEP_GAP_MIN: i64 = 4 * 60;

/// Start of the current waking stretch, from the minutes that had input
/// (`active`, sorted ascending) since `history_start`.
///
/// Returns the first active minute after the most recent gap of at least
/// [`SLEEP_GAP_MIN`]. With no such gap the user has been up the whole
/// history (an all-nighter), so it returns `history_start`. `None` when
/// there is no history at all; callers then fall back to [`hours_awake`].
pub fn awake_since(active: &[i64], now: i64, history_start: i64) -> Option<i64> {
    let &last = active.last()?;
    if now - last >= SLEEP_GAP_MIN {
        return Some(now);
    }
    for pair in active.windows(2).rev() {
        if pair[1] - pair[0] >= SLEEP_GAP_MIN {
            return Some(pair[1]);
        }
    }
    let first = active[0];
    Some(if first - history_start >= SLEEP_GAP_MIN {
        first
    } else {
        history_start
    })
}

/// Fallback estimate of hours awake from the user's usual wake hour, used
/// only when there's no activity history (see [`awake_since`]).
///
/// Without a sleep tracker we assume today started at the usual wake time.
/// Up to [`EARLY_WAKE_WINDOW_H`] before it reads as an early start (0 h).
pub fn hours_awake(clock_hour: f32, usual_wake_hour: f32) -> f32 {
    let since = (clock_hour - usual_wake_hour).rem_euclid(24.0);
    if since > 24.0 - EARLY_WAKE_WINDOW_H {
        0.0
    } else {
        since
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 2026-12-11 00:00 UTC.
    const MIDNIGHT_UTC: i64 = 20_798 * MINUTES_PER_DAY;

    #[test]
    fn applies_utc_offset() {
        // 16:30 UTC is 08:30 in UTC-8 (Pacific) and 01:30 next day in UTC+9.
        let t = MIDNIGHT_UTC + 16 * 60 + 30;
        assert_eq!(clock_hour(t, 0), 16.5);
        assert_eq!(clock_hour(t, -8 * 60), 8.5);
        assert_eq!(clock_hour(t, 9 * 60), 1.5);
        assert_eq!(local_day(t, 9 * 60), 20_799);
        assert_eq!(local_day(t, -8 * 60), 20_798);
    }

    #[test]
    fn negative_offset_before_local_midnight() {
        // 03:00 UTC is 19:00 the previous day in UTC-8.
        let t = MIDNIGHT_UTC + 3 * 60;
        assert_eq!(clock_hour(t, -480), 19.0);
        assert_eq!(local_day(t, -480), 20_797);
    }

    #[test]
    fn small_hours_belong_to_previous_study_day() {
        let one_am = MIDNIGHT_UTC + 60;
        let six_am = MIDNIGHT_UTC + 6 * 60;
        assert_eq!(study_day(one_am, 0), 20_797);
        assert_eq!(study_day(six_am, 0), 20_798);
    }

    #[test]
    fn awake_since_finds_last_sleep_gap() {
        let h = 60;
        // Active 0–2 h, slept 2–10 h, active again 10–12 h.
        let active: Vec<i64> = (0..2 * h).chain(10 * h..12 * h).collect();
        assert_eq!(awake_since(&active, 12 * h, -36 * h), Some(10 * h));
    }

    #[test]
    fn all_nighter_keeps_counting() {
        // Active every 30 min for 24 h straight: no sleep-length gap.
        let h = 60;
        let active: Vec<i64> = (0..48).map(|i| i * 30).collect();
        let since = awake_since(&active, 24 * h, -24 * h).unwrap();
        // First activity follows a long blank stretch → that was the wake.
        assert_eq!(since, 0);
        assert_eq!((24 * h - since) / h, 24);
    }

    #[test]
    fn history_without_gaps_starts_at_history() {
        let active: Vec<i64> = (0..100).collect();
        assert_eq!(awake_since(&active, 100, 0), Some(0));
    }

    #[test]
    fn long_idle_reads_as_just_woke_and_no_history_is_none() {
        assert_eq!(awake_since(&[0], 5 * 60, -100), Some(5 * 60));
        assert_eq!(awake_since(&[], 10, 0), None);
    }

    #[test]
    fn early_wake_window_boundary() {
        assert_eq!(hours_awake(6.0, 8.0), 22.0);
        assert_eq!(hours_awake(6.1, 8.0), 0.0);
        assert_eq!(hours_awake(0.5, 0.0), 0.5);
        assert_eq!(hours_awake(23.0, 23.5), 0.0);
    }

    #[test]
    fn half_hour_offsets_and_rollover_edge() {
        // 23:30 UTC is 05:00 next day in UTC+5:30 (India): new study day.
        let t = MIDNIGHT_UTC + 23 * 60 + 30;
        assert_eq!(clock_hour(t, 330), 5.0);
        assert_eq!(study_day(t, 330), 20_799);
        assert_eq!(study_day(t - 1, 330), 20_798);
        // UTC+5:45 (Nepal).
        assert_eq!(clock_hour(MIDNIGHT_UTC, 345), 5.75);
    }

    #[test]
    fn hours_awake_from_usual_wake() {
        assert_eq!(hours_awake(14.0, 8.0), 6.0);
        // 2 AM after waking at 8: 18 h awake (late night, not "just woke").
        assert_eq!(hours_awake(2.0, 8.0), 18.0);
        // 7 AM with an 8 AM usual wake: up early.
        assert_eq!(hours_awake(7.0, 8.0), 0.0);
    }
}
