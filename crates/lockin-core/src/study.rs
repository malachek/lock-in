//! Study planning for students short on time.
//!
//! The min-max insight: **after a point, sleep is worth more than another hour
//! of study.** Sleep before learning restores encoding capacity and sleep
//! after learning consolidates it, so an all-nighter usually trades a little
//! extra exposure for a lot of lost retention. This module answers:
//!
//! * When should I stop studying tonight? → [`sleep_cutoff`]
//! * How do I lay out the hours I have left today? → [`plan_day`]
//! * Which days before the exam should I review? → [`review_days`]
//!
//! All inputs are plain numbers (clock hours, days) so this stays pure.

use crate::goals::Goal;
use crate::planner::BreakKind;
use crate::sleep::SleepModel;
use serde::{Deserialize, Serialize};

/// Wind-down buffer between the last study block and bedtime (hours).
/// Tunable; screens and hard problems right before bed delay sleep onset.
pub const WIND_DOWN_H: f32 = 0.5;

/// An upcoming exam or deadline.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Exam {
    /// Whole days from today (0 = today, 1 = tomorrow).
    pub days_until: u32,
    /// Local clock hour the exam starts.
    pub start_hour: f32,
}

/// Latest clock hour to stop studying tonight.
///
/// Wake time is pulled earlier when there's an exam tomorrow so the student
/// is ~2 h awake before it starts (sleep inertia, travel), and the Memorize
/// mode gets its extra consolidation sleep via
/// [`SleepModel::recommended_bedtime`].
pub fn sleep_cutoff(
    sleep: &SleepModel,
    usual_wake_hour: f32,
    goal: Goal,
    exam: Option<Exam>,
) -> f32 {
    let wake = match exam {
        Some(e) if e.days_until == 1 => usual_wake_hour.min(e.start_hour - 2.0),
        _ => usual_wake_hour,
    };
    (sleep.recommended_bedtime(wake, goal) - WIND_DOWN_H).rem_euclid(24.0)
}

/// Hours before this count as "still last night" (students' days end late).
pub const DAY_ROLLOVER_H: f32 = 5.0;

/// True when `clock_hour` is at or past tonight's `cutoff_hour`, treating
/// 00:00–05:00 as the tail of the previous evening.
pub fn past_cutoff(clock_hour: f32, cutoff_hour: f32) -> bool {
    let unwrap = |h: f32| if h < DAY_ROLLOVER_H { h + 24.0 } else { h };
    unwrap(clock_hour) >= unwrap(cutoff_hour)
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Block {
    /// Clock hour the block starts.
    pub start_hour: f32,
    pub study_min: u32,
    /// Break after the block (0 for the last block of the day).
    pub break_min: u32,
    pub break_kind: Option<BreakKind>,
}

/// Lay out study blocks from `from_hour` until `cutoff_hour`, using the
/// mode's block and break lengths. Every third break is longer (movement +
/// food); the last block ends at the cutoff with no break.
pub fn plan_day(from_hour: f32, cutoff_hour: f32, goal: Goal) -> Vec<Block> {
    let p = goal.profile();
    let to_min = |h: f32| (h * 60.0).round() as i64;
    let start = to_min(from_hour);
    let mut end = to_min(cutoff_hour);
    if end <= start {
        end += 24 * 60;
    }
    let short_kind = if p.prefer_wakeful_rest {
        BreakKind::WakefulRest
    } else {
        BreakKind::Movement
    };

    let mut blocks = Vec::new();
    let mut t = start;
    while end - t >= 15 {
        let study = (p.target_block_min as i64).min(end - t);
        let n = blocks.len() + 1;
        let (brk, kind) = if n % 3 == 0 {
            (p.break_min * 2, BreakKind::Movement)
        } else {
            (p.break_min, short_kind)
        };
        let last = t + study + i64::from(brk) + 15 > end;
        blocks.push(Block {
            start_hour: ((t as f32) / 60.0).rem_euclid(24.0),
            study_min: study as u32,
            break_min: if last { 0 } else { brk },
            break_kind: if last { None } else { Some(kind) },
        });
        t += study + i64::from(brk);
    }
    blocks
}

/// Days (counted from today = 0) on which to review material for an exam
/// `days_until` days away, using expanding gaps (spacing effect). Always ends
/// with a light review the day before; never schedules the exam day itself.
pub fn review_days(days_until: u32) -> Vec<u32> {
    if days_until <= 1 {
        return vec![0];
    }
    let mut days = vec![0];
    let mut gap = 1;
    let mut d = 0;
    while d + gap < days_until - 1 {
        d += gap;
        days.push(d);
        gap *= 2;
    }
    if *days.last().unwrap_or(&0) != days_until - 1 {
        days.push(days_until - 1);
    }
    days
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sleep::SleepNight;

    fn rested() -> SleepModel {
        SleepModel {
            need_hours: 8.0,
            nights: vec![SleepNight { hours: 8.0 }; 14],
        }
    }

    #[test]
    fn cutoff_before_bedtime() {
        // bedtime 22:45 for 07:00 wake → cutoff 22:15
        let c = sleep_cutoff(&rested(), 7.0, Goal::Mixed, None);
        assert!((c - 22.25).abs() < 1e-3, "{c}");
    }

    #[test]
    fn early_exam_pulls_cutoff_earlier() {
        let exam = Exam {
            days_until: 1,
            start_hour: 8.0,
        };
        let normal = sleep_cutoff(&rested(), 7.0, Goal::Memorize, None);
        let eve = sleep_cutoff(&rested(), 7.0, Goal::Memorize, Some(exam));
        assert!(eve < normal, "{eve} vs {normal}");
    }

    #[test]
    fn cutoff_wraps_past_midnight() {
        assert!(past_cutoff(0.5, 23.0));
        assert!(past_cutoff(23.5, 23.0));
        assert!(!past_cutoff(21.0, 23.0));
        assert!(!past_cutoff(9.0, 23.0), "next morning is a new day");
        assert!(!past_cutoff(23.5, 0.5));
    }

    #[test]
    fn plan_fills_evening_and_ends_at_cutoff() {
        let blocks = plan_day(18.0, 22.0, Goal::Memorize);
        assert!(blocks.len() >= 4);
        let last = blocks.last().unwrap();
        assert_eq!(last.break_min, 0);
        let end = last.start_hour + last.study_min as f32 / 60.0;
        assert!(end <= 22.0 + 1e-3, "{end}");
        assert_eq!(blocks[0].break_kind, Some(BreakKind::WakefulRest));
        assert_eq!(blocks[2].break_kind, Some(BreakKind::Movement));
    }

    #[test]
    fn plan_handles_midnight_cutoff() {
        let blocks = plan_day(22.0, 0.5, Goal::Mixed);
        assert!(!blocks.is_empty());
    }

    #[test]
    fn review_days_expand_and_end_day_before() {
        assert_eq!(review_days(10), vec![0, 1, 3, 7, 9]);
        assert_eq!(review_days(1), vec![0]);
        assert_eq!(review_days(3), vec![0, 1, 2]);
    }
}
