//! The engine loop: sample OS → aggregate minute → persist → score → plan.
//!
//! Runs on a background thread, emits `engine://status` to all windows once a
//! second. All state is in [`EngineState`] behind a mutex shared with commands.

use lockin_core::{
    review_days, sleep_cutoff, ActivityWindow, BreakPlanner, Exam, FocusScore, Goal, PlannerInput,
    Recommendation, SleepModel, SleepNight,
};
use lockin_sensors::{ActivitySource, CategoryRules, MinuteAggregator, MockSource, Sample};
use lockin_store::Store;
use serde::Serialize;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

/// How many recent minutes to keep in memory for scoring.
const RECENT_CAP: usize = 60;

pub struct EngineState {
    pub goal: Goal,
    pub sleep: SleepModel,
    pub recent: VecDeque<ActivityWindow>,
    pub minutes_since_break: u32,
    pub wake_unix_minute: i64,
    /// Usual wake time (local clock hour). TODO(settings): persist + edit in UI.
    pub usual_wake_hour: f32,
    pub exam: Option<Exam>,
    pub store: Option<Store>,
    pub demo: bool,
}

pub type Shared = Arc<Mutex<EngineState>>;

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub goal: Goal,
    pub score: FocusScore,
    pub recommendation: Recommendation,
    pub minutes_since_break: u32,
    pub alertness: f32,
    pub sleep_debt_hours: f32,
    pub recommended_bedtime: f32,
    /// Stop studying by this local clock hour tonight.
    pub study_cutoff: f32,
    pub exam: Option<Exam>,
    /// Review days (0 = today) before the exam, if one is set.
    pub review_days: Vec<u32>,
    pub demo: bool,
}

pub fn now_unix_minute() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64 / 60)
        .unwrap_or(0)
}

/// Local clock hour. TODO(engine): use the OS timezone (e.g. `chrono::Local`);
/// UTC is a placeholder that keeps this crate dependency-light for now.
fn clock_hour(unix_minute: i64) -> f32 {
    (unix_minute.rem_euclid(1440) as f32) / 60.0
}

impl EngineState {
    pub fn new(store: Option<Store>, demo: bool) -> Self {
        Self {
            goal: Goal::default(),
            sleep: SleepModel {
                need_hours: 8.0,
                nights: vec![SleepNight { hours: 7.5 }; 7],
            },
            recent: VecDeque::with_capacity(RECENT_CAP),
            minutes_since_break: 0,
            wake_unix_minute: now_unix_minute(),
            usual_wake_hour: 8.0,
            exam: None,
            store,
            demo,
        }
    }

    pub fn status(&self) -> Status {
        let recent: Vec<_> = self.recent.iter().copied().collect();
        let now = now_unix_minute();
        let hours_awake = (now - self.wake_unix_minute) as f32 / 60.0;
        let alertness = self.sleep.alertness(hours_awake, clock_hour(now));
        let sleep_debt_hours = self.sleep.sleep_debt_hours();
        let tail = &recent[recent.len().saturating_sub(30)..];
        let cutoff = sleep_cutoff(&self.sleep, self.usual_wake_hour, self.goal, self.exam);
        let recommendation = BreakPlanner::new(self.goal).recommend(&PlannerInput {
            minutes_since_break: self.minutes_since_break,
            recent: &recent,
            alertness,
            sleep_debt_hours,
            clock_hour: clock_hour(now),
            sleep_cutoff_hour: Some(cutoff),
        });
        Status {
            goal: self.goal,
            score: FocusScore::compute(tail),
            recommendation,
            minutes_since_break: self.minutes_since_break,
            alertness,
            sleep_debt_hours,
            recommended_bedtime: self
                .sleep
                .recommended_bedtime(self.usual_wake_hour, self.goal),
            study_cutoff: cutoff,
            exam: self.exam,
            review_days: self
                .exam
                .map(|e| review_days(e.days_until))
                .unwrap_or_default(),
            demo: self.demo,
        }
    }

    fn push_minute(&mut self, w: ActivityWindow) {
        if self.recent.len() == RECENT_CAP {
            self.recent.pop_front();
        }
        self.recent.push_back(w);
        self.minutes_since_break += 1;
        if let Some(store) = &self.store {
            let now = now_unix_minute();
            let _ = store.put_minute(now, &w);
            if now % 60 == 0 {
                let _ = store.purge(now);
            }
        }
    }
}

fn demo_source() -> MockSource {
    let work = Sample {
        input_active: true,
        keystrokes: 3,
        pointer_events: 1,
        foreground_app: Some("code".into()),
    };
    let drift = Sample {
        foreground_app: Some("youtube".into()),
        ..work.clone()
    };
    MockSource::new([vec![work; 50], vec![drift; 10]].concat())
}

/// Spawn the sampling loop. In demo mode a minute lasts one second so the UI
/// can be exercised quickly.
pub fn spawn(app: AppHandle, state: Shared) {
    std::thread::spawn(move || {
        let demo = state.lock().map(|s| s.demo).unwrap_or(false);
        let mut source: Box<dyn ActivitySource + Send> = if demo {
            Box::new(demo_source())
        } else {
            Box::new(lockin_sensors::system::SystemSource)
        };
        let rules = CategoryRules::default();
        let mut agg = MinuteAggregator::new();
        // Demo: 60 samples every ~1 s real time. Live: 1 sample per second.
        let tick = if demo {
            Duration::from_millis(16)
        } else {
            Duration::from_secs(1)
        };
        let per_minute = 60;
        let emit_every = if demo { 60 } else { 1 };
        let mut n = 0u32;
        loop {
            agg.push(source.sample(), &rules);
            n += 1;
            if n.is_multiple_of(per_minute) {
                let w = agg.finish_minute();
                if let Ok(mut s) = state.lock() {
                    s.push_minute(w);
                }
            }
            if n.is_multiple_of(emit_every) {
                if let Ok(s) = state.lock() {
                    let _ = app.emit("engine://status", s.status());
                }
            }
            std::thread::sleep(tick);
        }
    });
}
