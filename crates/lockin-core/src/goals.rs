//! Study modes. Lock In is built for **university students short on time**
//! who want the most learning per hour *and* enough sleep to keep it.
//!
//! Each [`Goal`] maps to a [`GoalProfile`] of planner parameters. Defaults are
//! grounded in `docs/engine/science.md`; values marked "tunable" are reasoned
//! starting points, not literature constants.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    /// A normal study day mixing lectures, readings and assignments.
    #[default]
    Mixed,
    /// Exam prep: flashcards, definitions, retrieval practice. Sleep and
    /// wakeful rest are first-class, because consolidation happens off task.
    Memorize,
    /// Problem sets, coding, proofs. Protect flow, longer blocks.
    ProblemSets,
    /// Essays and reports. Schedule incubation breaks away from the draft.
    Writing,
}

/// Planner parameters for a study mode.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GoalProfile {
    /// Ideal study block before a proper break (minutes).
    pub target_block_min: u32,
    /// Never let a block exceed this, even mid-flow (minutes).
    pub max_block_min: u32,
    /// Default break length for a standard break (minutes).
    pub break_min: u32,
    /// Prefer eyes-closed, no-input "wakeful rest" breaks.
    pub prefer_wakeful_rest: bool,
    /// How strongly sleep/alertness shapes the plan, `0.0..=1.0`.
    pub sleep_weight: f32,
    /// Score drop (points) over the trend window that triggers an early break.
    pub decline_trigger: u8,
}

impl Goal {
    pub fn profile(self) -> GoalProfile {
        match self {
            Goal::Mixed => GoalProfile {
                target_block_min: 50,
                max_block_min: 90,
                break_min: 10,
                prefer_wakeful_rest: false,
                sleep_weight: 0.6,
                decline_trigger: 15,
            },
            Goal::Memorize => GoalProfile {
                target_block_min: 35,
                max_block_min: 60,
                break_min: 10,
                prefer_wakeful_rest: true,
                sleep_weight: 1.0,
                decline_trigger: 12,
            },
            Goal::ProblemSets => GoalProfile {
                target_block_min: 70,
                max_block_min: 105,
                break_min: 15,
                prefer_wakeful_rest: false,
                sleep_weight: 0.6,
                decline_trigger: 20,
            },
            Goal::Writing => GoalProfile {
                target_block_min: 45,
                max_block_min: 80,
                break_min: 15,
                prefer_wakeful_rest: false,
                sleep_weight: 0.7,
                decline_trigger: 15,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Goal; 4] = [
        Goal::Mixed,
        Goal::Memorize,
        Goal::ProblemSets,
        Goal::Writing,
    ];

    #[test]
    fn profiles_are_sane() {
        for g in ALL {
            let p = g.profile();
            assert!(p.target_block_min < p.max_block_min, "{g:?}");
            assert!((0.0..=1.0).contains(&p.sleep_weight));
        }
    }

    #[test]
    fn memorize_weights_sleep_most() {
        let m = Goal::Memorize.profile().sleep_weight;
        for g in ALL.into_iter().filter(|g| *g != Goal::Memorize) {
            assert!(m > g.profile().sleep_weight);
        }
    }
}
