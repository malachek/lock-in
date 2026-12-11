# Roadmap

Ordered by value to a time-poor student. Each item should become one or more
issues using the Feature template.

## v0.1 — Baseline (this scaffold)

- [x] Pure engine: focus score, study modes, break planner, sleep model, study cutoff, review days
- [x] Tauri shell with tray, dashboard and critter overlay
- [x] Local SQLite with 48 h / 30 d retention and wipe
- [x] Opt-in anonymous metrics schema (no sink wired yet)
- [x] CI, release pipeline, docs hub, agent workflow

## v0.2 — Usable daily

- [ ] Onboarding: study mode, usual wake time, sleep need, next exam
- [x] Persist settings (goal, wake time, exam) locally
- [x] Local timezone for clock math (replace UTC placeholder in `engine.rs`)
- [ ] Break notifications + "start break" timer with critter animation
- [ ] Editable app-category rules (which apps count as study)
- [x] Input counts via OS hooks (macOS Input Monitoring, Windows hook), with permission UX

## v0.3 — Plan around exams

- [ ] Multiple exams/deadlines, calendar import (.ics, local only)
- [ ] Today view: [`plan_day`](../engine/goals#day-plan) blocks on a timeline
- [ ] Review-day reminders; retrieval-practice prompts
- [ ] Sleep log import (Apple Health / wearables export), still local only

## v0.4 — Learn what works for _you_

- [ ] Personal calibration of score weights from break outcomes (on-device)
- [ ] Opt-in telemetry sink (HTTPS, no IDs) + aggregate dashboard for tuning defaults (opt-in, daily rollup and payload preview are wired; network sink waits on an endpoint)
- [ ] Optional AI coach: on-device or privacy-preserving summaries ("you focus best 9–11 AM")

## Later

- [ ] Mobile companion with on-device eye tracking (blink rate / gaze-off-screen as fatigue signal)
- [ ] Rive/Lottie critter animations, unlockable critters
