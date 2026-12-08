//! Content-free activity features.
//!
//! An [`ActivityWindow`] summarises one minute of activity. It deliberately has
//! **no** fields for window titles, URLs, keystroke values, screenshots or file
//! names. Adding such a field is a privacy-architecture change and needs an ADR
//! (see `docs/privacy/`).

use serde::{Deserialize, Serialize};

/// Coarse category of the foreground app, assigned locally by a user-editable
/// rule table. Only the category ever leaves the sensor layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AppCategory {
    /// Work tools for the user's current goal (IDE, docs, study app, ...).
    Focus,
    /// Communication and admin (mail, chat, calendar).
    Communication,
    /// Neither helpful nor harmful (file manager, settings).
    #[default]
    Neutral,
    /// Known time sinks the user flagged (social, video, games).
    Distracting,
}

impl AppCategory {
    /// How much a minute in this category contributes to "productive share".
    pub fn productivity_weight(self) -> f32 {
        match self {
            AppCategory::Focus => 1.0,
            AppCategory::Communication => 0.5,
            AppCategory::Neutral => 0.3,
            AppCategory::Distracting => 0.0,
        }
    }
}

/// One minute of aggregated, content-free activity.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ActivityWindow {
    /// Seconds (0..=60) with any keyboard/pointer input.
    pub active_secs: u8,
    /// Count of key-down events (never which keys).
    pub keystrokes: u16,
    /// Count of pointer clicks + scroll ticks.
    pub pointer_events: u16,
    /// Number of foreground-app switches during the minute.
    pub app_switches: u8,
    /// Dominant category of the foreground app this minute.
    pub category: AppCategory,
}

impl ActivityWindow {
    /// A fully idle minute.
    pub const IDLE: ActivityWindow = ActivityWindow {
        active_secs: 0,
        keystrokes: 0,
        pointer_events: 0,
        app_switches: 0,
        category: AppCategory::Neutral,
    };

    /// Fraction of the minute with input, clamped to `0.0..=1.0`.
    pub fn engagement(&self) -> f32 {
        (f32::from(self.active_secs) / 60.0).clamp(0.0, 1.0)
    }

    /// True when the user was away for (almost) the whole minute.
    pub fn is_idle(&self) -> bool {
        self.active_secs < 3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engagement_is_clamped() {
        let w = ActivityWindow {
            active_secs: 255,
            ..ActivityWindow::IDLE
        };
        assert_eq!(w.engagement(), 1.0);
        assert_eq!(ActivityWindow::IDLE.engagement(), 0.0);
    }

    /// Guard rail: the serialised shape is an explicit allowlist. If you add a
    /// field, you must update this list *and* the privacy data inventory.
    #[test]
    fn serialised_fields_are_allowlisted() {
        let v = serde_json::to_value(ActivityWindow::IDLE).unwrap();
        let mut keys: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "active_secs",
                "app_switches",
                "category",
                "keystrokes",
                "pointer_events"
            ]
        );
    }
}
