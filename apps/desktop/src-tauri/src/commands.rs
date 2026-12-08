//! IPC commands callable from the webview via `invoke(...)`.
//! Keep each command tiny: validate input, mutate state, return a Status.
//! TS mirrors live in `apps/desktop/src/lib/types.ts`.

use crate::engine::{Shared, Status};
use lockin_core::{Exam, Goal, SleepNight};
use tauri::State;

fn lock<'a>(
    state: &'a State<'_, Shared>,
) -> Result<std::sync::MutexGuard<'a, crate::engine::EngineState>, String> {
    state
        .lock()
        .map_err(|_| "engine state poisoned".to_string())
}

#[tauri::command]
pub fn get_status(state: State<'_, Shared>) -> Result<Status, String> {
    Ok(lock(&state)?.status())
}

#[tauri::command]
pub fn set_goal(state: State<'_, Shared>, goal: Goal) -> Result<Status, String> {
    let mut s = lock(&state)?;
    s.goal = goal;
    Ok(s.status())
}

#[tauri::command]
pub fn log_sleep(state: State<'_, Shared>, hours: f32) -> Result<Status, String> {
    if !(0.0..=16.0).contains(&hours) {
        return Err("hours must be between 0 and 16".into());
    }
    let mut s = lock(&state)?;
    s.sleep.nights.push(SleepNight { hours });
    let keep = lockin_core::sleep::DEBT_WINDOW_NIGHTS;
    let len = s.sleep.nights.len();
    if len > keep {
        s.sleep.nights.drain(..len - keep);
    }
    Ok(s.status())
}

#[tauri::command]
pub fn start_break(state: State<'_, Shared>) -> Result<Status, String> {
    let mut s = lock(&state)?;
    s.minutes_since_break = 0;
    Ok(s.status())
}

#[tauri::command]
pub fn wipe_data(state: State<'_, Shared>) -> Result<Status, String> {
    let mut s = lock(&state)?;
    if let Some(store) = &s.store {
        store.wipe().map_err(|e| e.to_string())?;
    }
    s.recent.clear();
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
    let mut s = lock(&state)?;
    s.exam = exam;
    Ok(s.status())
}
