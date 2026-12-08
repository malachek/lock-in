//! Break planner: turns score trends, time-on-task, goal and alertness into a
//! single, explainable [`Recommendation`].
//!
//! Design principle: **overall performance beats sustained focus.** We protect
//! genuine flow, but never past the goal's `max_block_min`, and we break early
//! when performance is visibly declining (vigilance decrement).

use crate::features::ActivityWindow;
use crate::goals::{Goal, GoalProfile};
use crate::score::{longest_focus_streak, FocusScore};
use serde::{Deserialize, Serialize};

/// Don't suggest anything this soon after a break (minutes).
const MIN_GAP_MIN: u32 = 10;
/// 20-20-20 eye-rest cadence (minutes).
const MICRO_EVERY_MIN: u32 = 20;
/// Trend window: compare the last N minutes against the N before.
const TREND_WINDOW: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BreakKind {
    /// 20 s look-away / eye rest. Non-blocking nudge.
    Micro,
    /// Stand, walk, stretch, water. Movement restores attention.
    Movement,
    /// Eyes closed, no input, no new information. Aids memory consolidation.
    WakefulRest,
    /// 10–20 min nap; only offered in the post-lunch dip with sleep debt.
    Nap,
    /// Leave the problem entirely (walk, shower) to let incubation work.
    Incubation,
    /// Stop for the night. More study now costs more retention than it adds.
    Sleep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// Time for the 20-20-20 eye rule.
    EyeRest,
    /// Reached the goal's target block length (adjusted for alertness).
    ScheduledBlock,
    /// Focus score is trending down.
    PerformanceDecline,
    /// Hard ceiling reached even though you are in flow.
    MaxBlock,
    /// Past tonight's sleep cutoff (see [`crate::study::sleep_cutoff`]).
    SleepCutoff,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BreakSuggestion {
    pub kind: BreakKind,
    pub minutes: u32,
    pub reason: Reason,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Recommendation {
    KeepGoing,
    Break(BreakSuggestion),
}

/// Everything the planner needs for one decision. Built by the app layer.
#[derive(Debug, Clone, Copy)]
pub struct PlannerInput<'a> {
    pub minutes_since_break: u32,
    /// Recent minutes, oldest first (ideally ≥ 20).
    pub recent: &'a [ActivityWindow],
    /// From [`crate::SleepModel::alertness`], `0.0..=1.0`.
    pub alertness: f32,
    pub sleep_debt_hours: f32,
    /// Local clock hour (0–24).
    pub clock_hour: f32,
    /// Tonight's study cutoff, if known (from [`crate::study::sleep_cutoff`]).
    pub sleep_cutoff_hour: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BreakPlanner {
    pub goal: Goal,
    pub profile: GoalProfile,
}

impl BreakPlanner {
    pub fn new(goal: Goal) -> Self {
        Self {
            goal,
            profile: goal.profile(),
        }
    }

    /// Target block length after adjusting for alertness (low alertness ⇒ shorter).
    pub fn effective_target_min(&self, alertness: f32) -> u32 {
        let w = self.profile.sleep_weight;
        let adj = 1.0 - w + w * alertness.clamp(0.0, 1.0);
        let scale = 0.6 + 0.4 * adj;
        ((self.profile.target_block_min as f32) * scale).round() as u32
    }

    /// Points the score dropped between the previous and latest trend window.
    pub fn score_decline(recent: &[ActivityWindow]) -> i32 {
        if recent.len() < TREND_WINDOW * 2 {
            return 0;
        }
        let split = recent.len() - TREND_WINDOW;
        let before = FocusScore::compute(&recent[split - TREND_WINDOW..split]).value;
        let after = FocusScore::compute(&recent[split..]).value;
        i32::from(before) - i32::from(after)
    }

    pub fn recommend(&self, input: &PlannerInput<'_>) -> Recommendation {
        // Sleep beats one more hour of cramming. Checked before the quiet gap
        // so a fresh break doesn't hide it.
        if let Some(cutoff) = input.sleep_cutoff_hour {
            if crate::study::past_cutoff(input.clock_hour, cutoff) {
                return Recommendation::Break(BreakSuggestion {
                    kind: BreakKind::Sleep,
                    minutes: 0,
                    reason: Reason::SleepCutoff,
                });
            }
        }

        let t = input.minutes_since_break;
        if t < MIN_GAP_MIN {
            return Recommendation::KeepGoing;
        }

        let p = &self.profile;
        let in_flow = {
            let tail = &input.recent[input.recent.len().saturating_sub(20)..];
            longest_focus_streak(tail) >= 15 && FocusScore::compute(tail).value >= 75
        };

        let reason = if t >= p.max_block_min {
            Some(Reason::MaxBlock)
        } else if t >= 20 && Self::score_decline(input.recent) >= i32::from(p.decline_trigger) {
            Some(Reason::PerformanceDecline)
        } else if t >= self.effective_target_min(input.alertness) && !in_flow {
            Some(Reason::ScheduledBlock)
        } else {
            None
        };

        match reason {
            Some(reason) => Recommendation::Break(BreakSuggestion {
                kind: self.pick_kind(input),
                minutes: self.pick_minutes(input, reason),
                reason,
            }),
            None if t.is_multiple_of(MICRO_EVERY_MIN) => Recommendation::Break(BreakSuggestion {
                kind: BreakKind::Micro,
                minutes: 1,
                reason: Reason::EyeRest,
            }),
            None => Recommendation::KeepGoing,
        }
    }

    fn pick_kind(&self, input: &PlannerInput<'_>) -> BreakKind {
        let post_lunch_dip = (13.0..16.0).contains(&input.clock_hour);
        if post_lunch_dip && input.sleep_debt_hours >= 2.0 && input.alertness < 0.45 {
            return BreakKind::Nap;
        }
        match self.goal {
            Goal::Memorize => BreakKind::WakefulRest,
            Goal::Writing => BreakKind::Incubation,
            Goal::Mixed | Goal::ProblemSets => BreakKind::Movement,
        }
    }

    fn pick_minutes(&self, input: &PlannerInput<'_>, reason: Reason) -> u32 {
        let base = self.profile.break_min;
        let longer = matches!(reason, Reason::MaxBlock) || input.alertness < 0.35;
        if longer {
            base + base / 2
        } else {
            base
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::AppCategory;

    fn focused() -> ActivityWindow {
        ActivityWindow {
            active_secs: 55,
            keystrokes: 100,
            pointer_events: 10,
            app_switches: 0,
            category: AppCategory::Focus,
        }
    }

    fn sloppy() -> ActivityWindow {
        ActivityWindow {
            active_secs: 30,
            keystrokes: 10,
            pointer_events: 30,
            app_switches: 4,
            category: AppCategory::Distracting,
        }
    }

    fn input(t: u32, recent: &[ActivityWindow]) -> PlannerInput<'_> {
        PlannerInput {
            minutes_since_break: t,
            recent,
            alertness: 0.8,
            sleep_debt_hours: 0.0,
            clock_hour: 10.0,
            sleep_cutoff_hour: Some(23.0),
        }
    }

    #[test]
    fn quiet_right_after_break() {
        let r = BreakPlanner::new(Goal::Mixed).recommend(&input(5, &[]));
        assert_eq!(r, Recommendation::KeepGoing);
    }

    #[test]
    fn protects_flow_until_max_block() {
        let recent = vec![focused(); 30];
        let p = BreakPlanner::new(Goal::Mixed);
        assert_eq!(p.recommend(&input(61, &recent)), Recommendation::KeepGoing);
        match p.recommend(&input(90, &recent)) {
            Recommendation::Break(b) => assert_eq!(b.reason, Reason::MaxBlock),
            r => panic!("{r:?}"),
        }
    }

    #[test]
    fn decline_triggers_early_break() {
        let mut recent = vec![focused(); 10];
        recent.extend(vec![sloppy(); 10]);
        match BreakPlanner::new(Goal::Mixed).recommend(&input(25, &recent)) {
            Recommendation::Break(b) => assert_eq!(b.reason, Reason::PerformanceDecline),
            r => panic!("{r:?}"),
        }
    }

    #[test]
    fn memorize_uses_wakeful_rest() {
        let recent = vec![sloppy(); 20];
        match BreakPlanner::new(Goal::Memorize).recommend(&input(45, &recent)) {
            Recommendation::Break(b) => assert_eq!(b.kind, BreakKind::WakefulRest),
            r => panic!("{r:?}"),
        }
    }

    #[test]
    fn low_alertness_shortens_blocks() {
        let p = BreakPlanner::new(Goal::Memorize);
        assert!(p.effective_target_min(0.2) < p.effective_target_min(0.9));
    }

    #[test]
    fn nap_offered_in_afternoon_dip_with_debt() {
        let recent = vec![sloppy(); 20];
        let i = PlannerInput {
            alertness: 0.3,
            sleep_debt_hours: 4.0,
            clock_hour: 14.0,
            ..input(60, &recent)
        };
        match BreakPlanner::new(Goal::Mixed).recommend(&i) {
            Recommendation::Break(b) => assert_eq!(b.kind, BreakKind::Nap),
            r => panic!("{r:?}"),
        }
    }

    #[test]
    fn micro_break_every_twenty_minutes() {
        let recent = vec![focused(); 20];
        match BreakPlanner::new(Goal::ProblemSets).recommend(&input(40, &recent)) {
            Recommendation::Break(b) => assert_eq!(b.kind, BreakKind::Micro),
            r => panic!("{r:?}"),
        }
    }

    #[test]
    fn sleep_cutoff_overrides_everything() {
        let recent = vec![focused(); 30];
        let i = PlannerInput {
            clock_hour: 0.75,
            ..input(3, &recent)
        };
        match BreakPlanner::new(Goal::Memorize).recommend(&i) {
            Recommendation::Break(b) => {
                assert_eq!(b.kind, BreakKind::Sleep);
                assert_eq!(b.reason, Reason::SleepCutoff);
            }
            r => panic!("{r:?}"),
        }
    }
}
