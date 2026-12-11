//! Real OS probes (macOS, Windows, Linux/X11).
//!
//! * Idle time via `user-idle` → `input_active`.
//! * Foreground app via `active-win-pos-rs` → `foreground_app` (app name only;
//!   the window **title is read by the OS API but immediately discarded**).
//! * Keystroke / pointer counts via [`InputCounter`] (counts only, ADR-0004).

use crate::{ActivitySource, InputAccess, InputCounter, Sample};

#[derive(Debug, Default)]
pub struct SystemSource {
    input: InputCounter,
}

impl SystemSource {
    pub fn input_access(&self) -> InputAccess {
        self.input.access()
    }
}

impl ActivitySource for SystemSource {
    fn sample(&mut self) -> Sample {
        let (keystrokes, pointer_events) = self.input.take();
        let input_active = keystrokes > 0
            || pointer_events > 0
            || user_idle::UserIdle::get_time()
                .map(|idle| idle.as_seconds() < 2)
                .unwrap_or(false);
        let foreground_app = active_win_pos_rs::get_active_window()
            .ok()
            .map(|w| w.app_name);
        Sample {
            input_active,
            keystrokes,
            pointer_events,
            foreground_app,
        }
    }
}
