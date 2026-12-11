//! # lockin-sensors
//!
//! Collects activity signals from the OS and folds them into one
//! [`ActivityWindow`] per minute. **Raw signals never leave this crate**: the
//! foreground app identifier is used in memory to pick a category, then
//! dropped. Nothing here touches disk or network.
//!
//! Add a new signal by extending [`Sample`], the [`MinuteAggregator`], and (if
//! it must persist) `ActivityWindow` — the last one needs a privacy ADR.

use lockin_core::{ActivityWindow, AppCategory};

pub mod input;
pub mod rules;
#[cfg(feature = "os")]
pub mod system;

pub use input::InputCounter;
pub use rules::CategoryRules;

/// Whether keystroke/pointer counts are available on this machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputAccess {
    /// Counts are flowing.
    Granted,
    /// The OS needs the user to allow it (macOS Input Monitoring).
    NeedsPermission,
    /// No counter on this OS (or hooks failed); score uses idle time only.
    Unsupported,
}

/// One short (≈1 s) poll of the OS. Transient, in-memory only.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sample {
    /// Any input since the previous sample.
    pub input_active: bool,
    /// Key-down events since the previous sample (count only).
    pub keystrokes: u16,
    /// Clicks + scroll ticks since the previous sample.
    pub pointer_events: u16,
    /// Opaque foreground-app identifier (bundle id / exe name). Never persisted.
    pub foreground_app: Option<String>,
}

/// Something that can be polled for [`Sample`]s.
pub trait ActivitySource {
    fn sample(&mut self) -> Sample;
}

/// Folds ~60 samples into one [`ActivityWindow`].
#[derive(Debug, Default)]
pub struct MinuteAggregator {
    active_secs: u8,
    keystrokes: u16,
    pointer_events: u16,
    switches: u8,
    last_app: Option<String>,
    category_secs: [u16; 4],
}

impl MinuteAggregator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, s: Sample, rules: &CategoryRules) {
        if s.input_active {
            self.active_secs = self.active_secs.saturating_add(1).min(60);
        }
        self.keystrokes = self.keystrokes.saturating_add(s.keystrokes);
        self.pointer_events = self.pointer_events.saturating_add(s.pointer_events);
        if let Some(app) = s.foreground_app {
            let cat = rules.categorize(&app);
            self.category_secs[cat_index(cat)] += 1;
            if self.last_app.as_deref().is_some_and(|prev| prev != app) {
                self.switches = self.switches.saturating_add(1);
            }
            self.last_app = Some(app);
        }
    }

    /// Emit the minute and reset counters. Keeps `last_app` (in memory) so a
    /// switch across the minute boundary is still counted.
    pub fn finish_minute(&mut self) -> ActivityWindow {
        let category = dominant(&self.category_secs);
        let w = ActivityWindow {
            active_secs: self.active_secs,
            keystrokes: self.keystrokes,
            pointer_events: self.pointer_events,
            app_switches: self.switches,
            category,
        };
        let last = self.last_app.take();
        *self = Self {
            last_app: last,
            ..Self::default()
        };
        w
    }
}

const CATS: [AppCategory; 4] = [
    AppCategory::Focus,
    AppCategory::Communication,
    AppCategory::Neutral,
    AppCategory::Distracting,
];

fn cat_index(c: AppCategory) -> usize {
    CATS.iter().position(|&x| x == c).unwrap_or(2)
}

fn dominant(secs: &[u16; 4]) -> AppCategory {
    let (i, &max) = secs
        .iter()
        .enumerate()
        .max_by_key(|(_, &v)| v)
        .unwrap_or((2, &0));
    if max == 0 {
        AppCategory::Neutral
    } else {
        CATS[i]
    }
}

/// Deterministic scripted source for tests and the UI demo mode.
#[derive(Debug, Default)]
pub struct MockSource {
    pub script: Vec<Sample>,
    pos: usize,
}

impl MockSource {
    pub fn new(script: Vec<Sample>) -> Self {
        Self { script, pos: 0 }
    }
}

impl ActivitySource for MockSource {
    fn sample(&mut self) -> Sample {
        if self.script.is_empty() {
            return Sample::default();
        }
        let s = self.script[self.pos % self.script.len()].clone();
        self.pos += 1;
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(app: &str, active: bool) -> Sample {
        Sample {
            input_active: active,
            keystrokes: 2,
            pointer_events: 0,
            foreground_app: Some(app.into()),
        }
    }

    #[test]
    fn aggregates_a_minute() {
        let rules = CategoryRules::default();
        let mut src = MockSource::new(
            [
                vec![s("code", true); 40],
                vec![s("youtube", true); 5],
                vec![s("code", false); 15],
            ]
            .concat(),
        );
        let mut agg = MinuteAggregator::new();
        for _ in 0..60 {
            agg.push(src.sample(), &rules);
        }
        let w = agg.finish_minute();
        assert_eq!(w.active_secs, 45);
        assert_eq!(w.app_switches, 2);
        assert_eq!(w.category, AppCategory::Focus);
        assert_eq!(w.keystrokes, 120);
    }

    #[test]
    fn reset_after_finish() {
        let mut agg = MinuteAggregator::new();
        agg.push(s("code", true), &CategoryRules::default());
        agg.finish_minute();
        assert_eq!(agg.finish_minute(), ActivityWindow::IDLE);
    }
}
