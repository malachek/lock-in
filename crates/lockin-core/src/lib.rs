//! # lockin-core
//!
//! The pure focus engine for Lock In, a study companion for university
//! students who want to min-max study time *and* sleep. **No OS access, no I/O, no clocks.**
//! Everything here is a deterministic function of its inputs so it can be
//! unit-tested exhaustively and reasoned about by humans and agents alike.
//!
//! Data flow:
//!
//! ```text
//! sensors (OS) ──► ActivityWindow (1-min aggregate, no content)
//!                      │
//!                      ▼
//!               score::FocusScore ──► planner::BreakPlanner ──► Recommendation
//!                                         ▲            ▲
//!                               goals::Goal        sleep::SleepModel
//!                                                  study (cutoff, day plan, reviews)
//! ```
//!
//! See `docs/engine/` for the science behind each module.

pub mod clock;
pub mod features;
pub mod goals;
pub mod planner;
pub mod score;
pub mod sleep;
pub mod study;

pub use features::{ActivityWindow, AppCategory};
pub use goals::Goal;
pub use planner::{BreakKind, BreakPlanner, PlannerInput, Recommendation};
pub use score::FocusScore;
pub use sleep::{SleepModel, SleepNight};
pub use study::{plan_day, review_days, sleep_cutoff, Exam};
