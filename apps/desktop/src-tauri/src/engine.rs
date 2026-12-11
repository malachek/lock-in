//! The engine loop: sample OS → aggregate minute → persist → score → plan.
//!
//! Runs on a background thread, emits `engine://status` to all windows once a
//! second. All state is in [`EngineState`] behind a mutex shared with commands.
//! Clock math is local time: the OS UTC offset is read here and passed into the
//! pure helpers in `lockin_core::clock`.

use lockin_core::clock::{self, clock_hour, study_day};
use lockin_core::{
    review_days, sleep_cutoff, ActivityWindow, BreakPlanner, Exam, FocusScore, Goal, PlannerInput,
    Recommendation, SleepModel, SleepNight,
};
use lockin_sensors::{
    ActivitySource, CategoryRules, InputAccess, MinuteAggregator, MockSource, Sample,
};
use lockin_store::{DailySummary, Settings, Store};
use lockin_telemetry::{
    AnonymousDailyMetrics, ExactDay, NoopSink, OsFamily, TelemetrySink, APP_VERSION,
};
use serde::Serialize;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

/// How many recent minutes to keep in memory for scoring.
const RECENT_CAP: usize = 60;

pub struct EngineState {
    pub settings: Settings,
    pub recent: VecDeque<ActivityWindow>,
    pub minutes_since_break: u32,
    /// Running summary for the current study day (persisted every minute).
    pub today: DailySummary,
    /// Whether the last minute ended on a break suggestion (to count each
    /// suggestion once, not once per minute).
    pub suggesting_break: bool,
    pub input_access: InputAccess,
    /// Start of the current waking stretch from activity history (unix
    /// minute), refreshed each minute. See `clock::awake_since`.
    pub awake_since: Option<i64>,
    pub store: Option<Store>,
    pub sink: Box<dyn TelemetrySink + Send>,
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
    pub usual_wake_hour: f32,
    pub sleep_need_hours: f32,
    pub telemetry_opt_in: bool,
    pub input_access: InputAccess,
    pub demo: bool,
}

pub fn now_unix_minute() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64 / 60)
        .unwrap_or(0)
}

/// Current local UTC offset in minutes. Read every call so DST changes and
/// travel are picked up without a restart.
pub fn utc_offset_min() -> i32 {
    chrono::Local::now().offset().local_minus_utc() / 60
}

/// Today's study day number on the local clock.
pub fn today() -> i64 {
    study_day(now_unix_minute(), utc_offset_min())
}

impl EngineState {
    pub fn new(store: Option<Store>, demo: bool) -> Self {
        let settings = store
            .as_ref()
            .and_then(|s| s.settings().ok())
            .unwrap_or_default();
        let day = today();
        let today = store
            .as_ref()
            .and_then(|s| s.daily(day).ok().flatten())
            .unwrap_or_else(|| DailySummary::new(day));
        let mut state = Self {
            settings,
            recent: VecDeque::with_capacity(RECENT_CAP),
            minutes_since_break: 0,
            today,
            suggesting_break: false,
            input_access: if demo {
                InputAccess::Granted
            } else {
                InputAccess::Unsupported
            },
            awake_since: None,
            store,
            sink: Box::new(NoopSink),
            demo,
        };
        if state.settings.prune(day) {
            let _ = state.save_settings();
        }
        state.refresh_awake_since(now_unix_minute());
        // Catch up on yesterday if the app was closed over the rollover.
        state.maybe_send_telemetry(day - 1);
        state
    }

    pub fn sleep_model(&self) -> SleepModel {
        let mut nights: Vec<_> = self
            .settings
            .sleep_nights
            .iter()
            .map(|n| SleepNight { hours: n.hours })
            .collect();
        if nights.is_empty() {
            // Nothing logged yet: assume a typical student week rather than
            // zero debt. A guess, unchanged from v0.1.
            nights = vec![SleepNight { hours: 7.5 }; 7];
        }
        SleepModel {
            need_hours: self.settings.sleep_need_hours,
            nights,
        }
    }

    /// The saved exam as days-from-today; `None` once it has passed.
    pub fn exam(&self) -> Option<Exam> {
        let e = self.settings.exam?;
        let days = u32::try_from(e.day - today()).ok()?;
        Some(Exam {
            days_until: days,
            start_hour: e.start_hour,
        })
    }

    pub fn status(&self) -> Status {
        let recent: Vec<_> = self.recent.iter().copied().collect();
        let hour = clock_hour(now_unix_minute(), utc_offset_min());
        let goal = self.settings.goal;
        let wake = self.settings.usual_wake_hour;
        let sleep = self.sleep_model();
        let exam = self.exam();
        let awake = match self.awake_since {
            Some(start) => (now_unix_minute() - start).max(0) as f32 / 60.0,
            None => clock::hours_awake(hour, wake),
        };
        let alertness = sleep.alertness(awake, hour);
        let sleep_debt_hours = sleep.sleep_debt_hours();
        let tail = &recent[recent.len().saturating_sub(30)..];
        let cutoff = sleep_cutoff(&sleep, wake, goal, exam);
        let recommendation = BreakPlanner::new(goal).recommend(&PlannerInput {
            minutes_since_break: self.minutes_since_break,
            recent: &recent,
            alertness,
            sleep_debt_hours,
            clock_hour: hour,
            sleep_cutoff_hour: Some(cutoff),
        });
        Status {
            goal,
            score: FocusScore::compute(tail),
            recommendation,
            minutes_since_break: self.minutes_since_break,
            alertness,
            sleep_debt_hours,
            recommended_bedtime: sleep.recommended_bedtime(wake, goal),
            study_cutoff: cutoff,
            exam,
            review_days: exam.map(|e| review_days(e.days_until)).unwrap_or_default(),
            usual_wake_hour: wake,
            sleep_need_hours: self.settings.sleep_need_hours,
            telemetry_opt_in: self.settings.telemetry_opt_in,
            input_access: self.input_access,
            demo: self.demo,
        }
    }

    pub fn save_settings(&self) -> Result<(), String> {
        match &self.store {
            Some(store) => store
                .put_settings(&self.settings)
                .map_err(|e| e.to_string()),
            None => Ok(()),
        }
    }

    /// Re-derive when the user last woke from the 48 h of stored minutes.
    fn refresh_awake_since(&mut self, now: i64) {
        let Some(store) = &self.store else { return };
        let history_start = now - store.retention.minutes_keep_hours * 60;
        self.awake_since = store
            .active_minutes_between(history_start, now + 1)
            .ok()
            .and_then(|active| clock::awake_since(&active, now, history_start));
    }

    fn save_today(&self) {
        if let Some(store) = &self.store {
            let _ = store.put_daily(&self.today);
        }
    }

    pub fn record_break_taken(&mut self) {
        self.minutes_since_break = 0;
        self.today.breaks_taken += 1;
        self.save_today();
    }

    /// What would be sent for `summary`, exactly. Goal and sleep debt are the
    /// current values, which at the morning rollover are the previous day's. Also used for the in-app
    /// "see what's shared" preview.
    pub fn metrics_for(&self, summary: &DailySummary) -> AnonymousDailyMetrics {
        AnonymousDailyMetrics::from_exact(
            ExactDay {
                goal: self.settings.goal,
                avg_score: summary.avg_score,
                active_minutes: summary.active_minutes,
                breaks_suggested: summary.breaks_suggested,
                breaks_taken: summary.breaks_taken,
                sleep_debt_hours: self.sleep_model().sleep_debt_hours(),
            },
            APP_VERSION,
            OsFamily::current(),
        )
    }

    /// Hand a finished study day to the sink if the user opted in.
    fn maybe_send_telemetry(&mut self, day: i64) {
        let Some(store) = &self.store else { return };
        let Ok(Some(summary)) = store.daily(day) else {
            return;
        };
        let s = &self.settings;
        if !lockin_telemetry::should_send(
            s.telemetry_opt_in,
            s.telemetry_last_sent_day,
            day,
            summary.active_minutes,
        ) {
            return;
        }
        let m = self.metrics_for(&summary);
        self.sink.send(&m);
        self.settings.telemetry_last_sent_day = Some(day);
        let _ = self.save_settings();
    }

    fn push_minute(&mut self, w: ActivityWindow) {
        if self.recent.len() == RECENT_CAP {
            self.recent.pop_front();
        }
        self.recent.push_back(w);
        self.minutes_since_break += 1;

        let now = now_unix_minute();
        let day = study_day(now, utc_offset_min());
        if day != self.today.day {
            let finished = self.today.day;
            self.today = DailySummary::new(day);
            // A suggestion still showing counts again on the new day.
            self.suggesting_break = false;
            if self.settings.prune(day) {
                let _ = self.save_settings();
            }
            self.maybe_send_telemetry(finished);
        }
        let status = self.status();
        self.today.add_minute(status.score.value, w.active_secs > 0);
        let is_break = matches!(status.recommendation, Recommendation::Break(_));
        if is_break && !self.suggesting_break {
            self.today.breaks_suggested += 1;
        }
        self.suggesting_break = is_break;

        if let Some(store) = &self.store {
            let _ = store.put_minute(now, &w);
            let _ = store.put_daily(&self.today);
            if now % 60 == 0 {
                let _ = store.purge(now);
            }
        }
        self.refresh_awake_since(now);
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

enum Source {
    Demo(MockSource),
    System(lockin_sensors::system::SystemSource),
}

impl Source {
    fn sample(&mut self) -> Sample {
        match self {
            Self::Demo(s) => s.sample(),
            Self::System(s) => s.sample(),
        }
    }

    fn input_access(&self) -> InputAccess {
        match self {
            Self::Demo(_) => InputAccess::Granted,
            Self::System(s) => s.input_access(),
        }
    }
}

/// Spawn the sampling loop. In demo mode a minute lasts one second so the UI
/// can be exercised quickly.
pub fn spawn(app: AppHandle, state: Shared) {
    std::thread::spawn(move || {
        let demo = state.lock().map(|s| s.demo).unwrap_or(false);
        let mut source = if demo {
            Source::Demo(demo_source())
        } else {
            Source::System(lockin_sensors::system::SystemSource::default())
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
                    s.input_access = source.input_access();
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
