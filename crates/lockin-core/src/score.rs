//! Focus score (0–100), computed over a rolling window of minutes.
//!
//! The score blends four interpretable components so the UI can explain *why*
//! a score is what it is (explainability is a product requirement):
//!
//! | component     | meaning                                         | weight |
//! |---------------|-------------------------------------------------|--------|
//! | engagement    | share of time with input                        | 0.25   |
//! | productive    | category-weighted share of active time          | 0.35   |
//! | stability     | penalises rapid app switching (context cost)    | 0.25   |
//! | flow          | bonus for long unbroken focused streaks         | 0.15   |
//!
//! Weights live in [`ScoreWeights`] so they can be tuned (and A/B'd against
//! anonymous aggregate outcomes) without touching the formula.

use crate::features::{ActivityWindow, AppCategory};
use serde::{Deserialize, Serialize};

/// Tunable weights. Must sum to ~1.0.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScoreWeights {
    pub engagement: f32,
    pub productive: f32,
    pub stability: f32,
    pub flow: f32,
    /// Switches/minute at which stability reaches 0.
    pub switch_saturation: f32,
    /// Focused-streak length (minutes) that earns the full flow bonus.
    pub flow_full_minutes: u32,
}

impl Default for ScoreWeights {
    fn default() -> Self {
        Self {
            engagement: 0.25,
            productive: 0.35,
            stability: 0.25,
            flow: 0.15,
            switch_saturation: 4.0,
            flow_full_minutes: 25,
        }
    }
}

/// A focus score plus its explainable components (each `0.0..=1.0`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FocusScore {
    /// Overall score, `0..=100`.
    pub value: u8,
    pub engagement: f32,
    pub productive: f32,
    pub stability: f32,
    pub flow: f32,
}

impl FocusScore {
    /// Compute the score with default weights.
    pub fn compute(minutes: &[ActivityWindow]) -> Self {
        Self::compute_with(minutes, &ScoreWeights::default())
    }

    /// Compute the score with explicit weights. An empty slice scores 0.
    pub fn compute_with(minutes: &[ActivityWindow], w: &ScoreWeights) -> Self {
        if minutes.is_empty() {
            return Self {
                value: 0,
                engagement: 0.0,
                productive: 0.0,
                stability: 0.0,
                flow: 0.0,
            };
        }
        let n = minutes.len() as f32;

        let engagement = minutes.iter().map(ActivityWindow::engagement).sum::<f32>() / n;

        let active: Vec<_> = minutes.iter().filter(|m| !m.is_idle()).collect();
        let productive = if active.is_empty() {
            0.0
        } else {
            active
                .iter()
                .map(|m| m.category.productivity_weight())
                .sum::<f32>()
                / active.len() as f32
        };

        let switches_per_min = minutes
            .iter()
            .map(|m| f32::from(m.app_switches))
            .sum::<f32>()
            / n;
        let stability = (1.0 - switches_per_min / w.switch_saturation).clamp(0.0, 1.0);

        let flow = (longest_focus_streak(minutes) as f32 / w.flow_full_minutes as f32).min(1.0);

        let raw = w.engagement * engagement
            + w.productive * productive
            + w.stability * stability
            + w.flow * flow;
        let value = (raw * 100.0).round().clamp(0.0, 100.0) as u8;

        Self {
            value,
            engagement,
            productive,
            stability,
            flow,
        }
    }
}

/// Longest run of consecutive non-idle, focus-category, low-switch minutes.
pub fn longest_focus_streak(minutes: &[ActivityWindow]) -> u32 {
    let mut best = 0;
    let mut cur = 0;
    for m in minutes {
        if !m.is_idle() && m.category == AppCategory::Focus && m.app_switches <= 1 {
            cur += 1;
            best = best.max(cur);
        } else {
            cur = 0;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn focused() -> ActivityWindow {
        ActivityWindow {
            active_secs: 55,
            keystrokes: 120,
            pointer_events: 10,
            app_switches: 0,
            category: AppCategory::Focus,
        }
    }

    fn scattered() -> ActivityWindow {
        ActivityWindow {
            active_secs: 40,
            keystrokes: 20,
            pointer_events: 40,
            app_switches: 5,
            category: AppCategory::Distracting,
        }
    }

    #[test]
    fn empty_is_zero() {
        assert_eq!(FocusScore::compute(&[]).value, 0);
    }

    #[test]
    fn deep_focus_scores_high() {
        let s = FocusScore::compute(&vec![focused(); 30]);
        assert!(s.value >= 90, "{s:?}");
        assert_eq!(s.flow, 1.0);
    }

    #[test]
    fn scattered_scores_low() {
        let s = FocusScore::compute(&vec![scattered(); 30]);
        assert!(s.value <= 25, "{s:?}");
    }

    #[test]
    fn score_is_monotonic_in_switching() {
        let calm = FocusScore::compute(&[focused(); 10]);
        let busy = FocusScore::compute(
            &[ActivityWindow {
                app_switches: 3,
                ..focused()
            }; 10],
        );
        assert!(calm.value > busy.value);
    }

    #[test]
    fn streak_resets_on_idle() {
        let mut v = vec![focused(); 5];
        v.push(ActivityWindow::IDLE);
        v.extend(vec![focused(); 3]);
        assert_eq!(longest_focus_streak(&v), 5);
    }
}
