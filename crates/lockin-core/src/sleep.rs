//! Sleep & alertness: a simplified **two-process model** (Borbély, 1982).
//!
//! * **Process S** (homeostatic sleep pressure) rises exponentially while awake
//!   and decays while asleep.
//! * **Process C** (circadian rhythm) is a ~24 h oscillation with a smaller
//!   ~12 h harmonic that produces the early-afternoon dip.
//!
//! Alertness ≈ C − S − debt penalty, normalised to `0.0..=1.0`. Sleep debt is
//! accumulated over the last 14 nights with recent nights weighted more.
//! Parameters are textbook defaults and are intentionally easy to tune.

use crate::goals::Goal;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

/// Rise time constant of process S while awake (hours).
const TAU_RISE_H: f32 = 18.2;
/// Hour of day (local) at which the circadian component peaks.
const CIRCADIAN_PEAK_H: f32 = 17.0;
/// Number of nights considered for sleep debt.
pub const DEBT_WINDOW_NIGHTS: usize = 14;

/// One night of sleep, as entered by the user or imported from a wearable.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SleepNight {
    pub hours: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SleepModel {
    /// The user's personal sleep need (hours). Default 8.0.
    pub need_hours: f32,
    /// Recent nights, oldest first, most recent last.
    pub nights: Vec<SleepNight>,
}

impl Default for SleepModel {
    fn default() -> Self {
        Self {
            need_hours: 8.0,
            nights: Vec::new(),
        }
    }
}

impl SleepModel {
    /// Weighted sleep debt in hours over the last [`DEBT_WINDOW_NIGHTS`].
    /// Recent nights weigh up to 2×; surplus sleep pays debt back at half rate.
    pub fn sleep_debt_hours(&self) -> f32 {
        let recent = self.nights.iter().rev().take(DEBT_WINDOW_NIGHTS);
        let mut debt = 0.0;
        for (i, n) in recent.enumerate() {
            let weight = 2.0 - (i as f32 / DEBT_WINDOW_NIGHTS as f32);
            let delta = self.need_hours - n.hours;
            debt += if delta > 0.0 {
                delta * weight
            } else {
                delta * weight * 0.5
            };
        }
        (debt / 2.0).max(0.0)
    }

    /// Process S in `0..1` after `hours_awake` hours, starting from a rested state.
    pub fn sleep_pressure(hours_awake: f32) -> f32 {
        let s0 = 0.2;
        1.0 - (1.0 - s0) * (-hours_awake.max(0.0) / TAU_RISE_H).exp()
    }

    /// Process C in `-1..1` at a local clock hour (0–24).
    pub fn circadian(clock_hour: f32) -> f32 {
        let phase = 2.0 * PI * (clock_hour - CIRCADIAN_PEAK_H) / 24.0;
        let main = phase.cos();
        // 12 h harmonic, peaking at the circadian peak and dipping ~6 h before
        // it, giving a mild early-afternoon dip.
        let harmonic = (2.0 * phase).cos();
        (0.8 * main + 0.2 * harmonic).clamp(-1.0, 1.0)
    }

    /// Estimated alertness `0.0..=1.0`.
    pub fn alertness(&self, hours_awake: f32, clock_hour: f32) -> f32 {
        let s = Self::sleep_pressure(hours_awake);
        let c = Self::circadian(clock_hour);
        let debt_penalty = (self.sleep_debt_hours() / 10.0).min(0.4);
        // Map C from -1..1 to 0..1 and blend.
        let raw = 0.55 * ((c + 1.0) / 2.0) + 0.45 * (1.0 - s) - debt_penalty;
        raw.clamp(0.0, 1.0)
    }

    /// Recommended bedtime (local clock hour, 0–24) to wake at `wake_hour`.
    ///
    /// Adds up to 1 h of debt payback; the Memorize goal adds another 30 min,
    /// because consolidation is front-loaded into a full night (SWS/REM).
    pub fn recommended_bedtime(&self, wake_hour: f32, goal: Goal) -> f32 {
        let payback = (self.sleep_debt_hours() * 0.25).min(1.0);
        let memory_bonus = if goal == Goal::Memorize { 0.5 } else { 0.0 };
        let in_bed = self.need_hours + payback + memory_bonus + 0.25; // ~15 min to fall asleep
        (wake_hour - in_bed).rem_euclid(24.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(hours: &[f32]) -> SleepModel {
        SleepModel {
            need_hours: 8.0,
            nights: hours.iter().map(|&h| SleepNight { hours: h }).collect(),
        }
    }

    #[test]
    fn no_debt_when_rested() {
        assert_eq!(model(&[8.0; 14]).sleep_debt_hours(), 0.0);
        assert_eq!(model(&[9.0; 14]).sleep_debt_hours(), 0.0);
    }

    #[test]
    fn short_nights_accumulate_debt() {
        let d = model(&[6.0; 7]).sleep_debt_hours();
        assert!(d > 10.0 && d < 15.0, "{d}");
    }

    #[test]
    fn pressure_rises_while_awake() {
        assert!(SleepModel::sleep_pressure(16.0) > SleepModel::sleep_pressure(2.0));
    }

    #[test]
    fn circadian_trough_before_dawn() {
        assert!(SleepModel::circadian(4.0) < SleepModel::circadian(17.0));
        assert!(SleepModel::circadian(4.0) < -0.5);
    }

    #[test]
    fn debt_lowers_alertness() {
        let rested = model(&[8.0; 14]).alertness(4.0, 11.0);
        let tired = model(&[5.0; 14]).alertness(4.0, 11.0);
        assert!(rested > tired);
    }

    #[test]
    fn memorize_goes_to_bed_earlier() {
        let m = model(&[8.0; 14]);
        let balanced = m.recommended_bedtime(7.0, Goal::Mixed);
        let memory = m.recommended_bedtime(7.0, Goal::Memorize);
        assert!((balanced - 22.75).abs() < 1e-3, "{balanced}");
        assert!((memory - 22.25).abs() < 1e-3, "{memory}");
    }
}
