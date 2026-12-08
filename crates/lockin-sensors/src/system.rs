//! Real OS probes (macOS, Windows, Linux/X11).
//!
//! * Idle time via `user-idle` → `input_active`.
//! * Foreground app via `active-win-pos-rs` → `foreground_app` (app name only;
//!   the window **title is read by the OS API but immediately discarded**).
//!
//! TODO(sensors): keystroke / pointer *counts* need a global input hook
//! (macOS Accessibility / Input Monitoring permission, Windows low-level hook).
//! Until then counts are 0 and engagement comes from idle time alone.

use crate::{ActivitySource, Sample};

#[derive(Debug, Default)]
pub struct SystemSource;

impl ActivitySource for SystemSource {
    fn sample(&mut self) -> Sample {
        let input_active = user_idle::UserIdle::get_time()
            .map(|idle| idle.as_seconds() < 2)
            .unwrap_or(false);
        let foreground_app = active_win_pos_rs::get_active_window()
            .ok()
            .map(|w| w.app_name);
        Sample {
            input_active,
            keystrokes: 0,
            pointer_events: 0,
            foreground_app,
        }
    }
}
