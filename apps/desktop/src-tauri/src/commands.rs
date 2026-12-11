//! IPC commands callable from the webview via `invoke(...)`.
//! Keep each command tiny: validate input, mutate state, persist, return a Status.
//! TS mirrors live in `apps/desktop/src/lib/types.ts`.

use crate::engine::{today, EngineState, Shared, Status};
use lockin_core::{Exam, Goal};
use lockin_sensors::InputAccess;
use lockin_store::{DailySummary, Settings, StoredExam};
use lockin_telemetry::AnonymousDailyMetrics;
use std::sync::MutexGuard;
use tauri::State;

fn lock<'a>(state: &'a State<'_, Shared>) -> Result<MutexGuard<'a, EngineState>, String> {
    state
        .lock()
        .map_err(|_| "engine state poisoned".to_string())
}

/// Apply a settings change, persist it, and return the new status.
fn update(state: &State<'_, Shared>, f: impl FnOnce(&mut Settings)) -> Result<Status, String> {
    let mut s = lock(state)?;
    f(&mut s.settings);
    s.save_settings()?;
    Ok(s.status())
}

#[tauri::command]
pub fn get_status(state: State<'_, Shared>) -> Result<Status, String> {
    Ok(lock(&state)?.status())
}

#[tauri::command]
pub fn set_goal(state: State<'_, Shared>, goal: Goal) -> Result<Status, String> {
    update(&state, |s| s.goal = goal)
}

#[tauri::command]
pub fn log_sleep(state: State<'_, Shared>, hours: f32) -> Result<Status, String> {
    if !(0.0..=16.0).contains(&hours) {
        return Err("hours must be between 0 and 16".into());
    }
    let day = today();
    update(&state, |s| s.log_sleep(day, hours))
}

/// Usual wake time (local clock hour) and personal sleep need (hours).
#[tauri::command]
pub fn set_schedule(
    state: State<'_, Shared>,
    usual_wake_hour: f32,
    sleep_need_hours: f32,
) -> Result<Status, String> {
    if !(0.0..24.0).contains(&usual_wake_hour) || !(4.0..=12.0).contains(&sleep_need_hours) {
        return Err("invalid schedule".into());
    }
    update(&state, |s| {
        s.usual_wake_hour = usual_wake_hour;
        s.sleep_need_hours = sleep_need_hours;
    })
}

#[tauri::command]
pub fn start_break(state: State<'_, Shared>) -> Result<Status, String> {
    let mut s = lock(&state)?;
    s.record_break_taken();
    Ok(s.status())
}

/// Delete everything: activity, daily summaries and settings.
#[tauri::command]
pub fn wipe_data(state: State<'_, Shared>) -> Result<Status, String> {
    let mut s = lock(&state)?;
    if let Some(store) = &s.store {
        store.wipe().map_err(|e| e.to_string())?;
    }
    s.recent.clear();
    s.settings = Settings::default();
    s.today = DailySummary::new(today());
    s.minutes_since_break = 0;
    Ok(s.status())
}

/// Set (or clear, with `None`) the next exam/deadline.
#[tauri::command]
pub fn set_exam(state: State<'_, Shared>, exam: Option<Exam>) -> Result<Status, String> {
    if let Some(e) = exam {
        if !(0.0..24.0).contains(&e.start_hour) || e.days_until > 365 {
            return Err("invalid exam".into());
        }
    }
    let day = today();
    update(&state, |s| {
        s.exam = exam.map(|e| StoredExam {
            day: day + i64::from(e.days_until),
            start_hour: e.start_hour,
        });
    })
}

/// Opt in or out of anonymous bucketed metrics.
#[tauri::command]
pub fn set_telemetry(state: State<'_, Shared>, opt_in: bool) -> Result<Status, String> {
    let day = today();
    update(&state, |s| {
        s.telemetry_opt_in = opt_in;
        // Opting in never back-fills: today already has minutes from before
        // the opt-in, so the first record is tomorrow's.
        if opt_in {
            s.telemetry_last_sent_day = Some(day);
        }
    })
}

/// Exactly what would be shared for today so far, for the privacy preview.
#[tauri::command]
pub fn telemetry_preview(state: State<'_, Shared>) -> Result<AnonymousDailyMetrics, String> {
    let s = lock(&state)?;
    Ok(s.metrics_for(&s.today))
}

/// Ask the OS for input-count permission (macOS shows its prompt once).
#[tauri::command]
pub fn request_input_access(state: State<'_, Shared>) -> Result<Status, String> {
    let access = lockin_sensors::input::request_access();
    let mut s = lock(&state)?;
    if s.input_access != InputAccess::Granted {
        s.input_access = access;
    }
    Ok(s.status())
}
