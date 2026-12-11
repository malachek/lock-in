# 0004. Real input counts, local settings, telemetry wiring

- Status: Proposed
- Date: 2026-12-11

## Context

v0.1 left three gaps that block daily use: keystroke/pointer counts were
always 0 (engagement came from idle time only), settings reset on every
launch, and the opt-in telemetry schema existed but nothing fed it. Each one
touches what we collect, store or could send, so it needs a decision.

## Decision

**Input counts (counts only, never content).**

- macOS: poll `CGEventSourceCounterForEventType` (key-down, mouse-down,
  scroll) once a second and keep the delta. No event tap: the app never
  receives an event or a key code. Access is checked with
  `CGPreflightListenEventAccess`; the dashboard asks for Input Monitoring
  only when counts are not flowing, with a plain explanation.
- Windows: `WH_KEYBOARD_LL` / `WH_MOUSE_LL` hooks on one thread. Callbacks
  look only at the message id and bump an atomic counter; the event struct
  (key code, cursor position) is passed on unread.
- Linux: unsupported for now; idle time only.
- The Windows hooks need FFI, so `lockin-sensors/src/input.rs` has the only
  `#[allow(unsafe_code)]` in the workspace, in one small, commented module.

**Settings** (goal, usual wake time, sleep need, next exam as a study day,
logged sleep tagged by study day, telemetry opt-in and last-sent day) are
stored as one JSON row in the local SQLite `settings` table. Retention: a past
exam is dropped and sleep older than 14 days expires, checked at launch and
each morning rollover. The wipe button clears everything.

**Hours awake** now come from the stored minute history: the end of the last
≥ 4 h stretch without input is read as the wake-up, so an all-nighter keeps
counting instead of resetting at the usual wake time. With no history, the
usual wake time is the fallback.

**Telemetry wiring.** The engine keeps a per-study-day `daily` summary and,
once a day and only after opt-in, hands yesterday's bucketed
`AnonymousDailyMetrics` to the sink. Opting in never back-fills old days. The
dashboard shows the exact payload on request. The first record after opting
in is for the next full day. The sink stays `NoopSink` until
a collection endpoint exists, so nothing leaves the device yet.

## Consequences

- Engagement and flow use real typing/clicking rhythm on macOS and Windows.
- macOS users see one permission prompt; declining is fine.
- Some antivirus tools flag low-level keyboard hooks on Windows; signing the
  app and explaining counts-only in onboarding matters.
- Persisted settings include sleep hours and an exam date. They never leave
  the device and are covered by the wipe.
- When a network sink lands, send at a random delay rather than right at the
  5 AM rollover or launch, so timing doesn't hint at timezone or habits.
- `scripts/privacy-check.sh` now blocks key-reading crates (`rdev`,
  `willhook`, `inputbot`) and any code that reads hook/tap event contents.
- Turning on network sending is a separate, small change (HTTPS client in
  `lockin-telemetry`, endpoint, server-side no-IP-logging) with its own review.

## Alternatives considered

- `rdev` / `willhook` / `device_query`: they decode key identities in-process
  (and `device_query` reads key state); we want code that cannot see keys.
- macOS `CGEventTap`: needs the same permission but delivers every event,
  including key codes. Counters are enough.
- A separate settings file: SQLite is already there, transactional and wiped
  in one place.
