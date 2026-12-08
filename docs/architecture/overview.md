# Architecture overview

```text
┌───────────────────────── Lock In desktop (Tauri 2) ─────────────────────────┐
│                                                                             │
│  React webviews                       Rust process                          │
│  ┌──────────────┐  invoke / events   ┌──────────────────────────────────┐   │
│  │ main:        │ ◄────────────────► │ src-tauri: engine loop, commands, │   │
│  │  dashboard   │   engine://status  │ tray, windows                     │   │
│  ├──────────────┤                    └──────┬───────────┬───────────┬───┘   │
│  │ critter:     │                           │           │           │       │
│  │  overlay     │              lockin-sensors  lockin-core  lockin-store     │
│  └──────────────┘              (OS probes)     (pure logic) (SQLite, purge)  │
│                                                             │               │
│                                                  lockin-telemetry (opt-in)  │
└─────────────────────────────────────────────────────────────┼───────────────┘
                                                              ▼
                                          bucketed, ID-free daily metrics only
```

## Data flow

1. **Sample** (1 Hz): `lockin-sensors` reads idle time and the foreground app
   name. The app name is mapped to a category and dropped.
2. **Aggregate** (per minute): `MinuteAggregator` emits an `ActivityWindow`
   (active seconds, counts, switches, category). No content.
3. **Persist**: `lockin-store` writes the minute to local SQLite and purges
   anything past retention.
4. **Decide**: `lockin-core` computes the focus score, alertness, tonight's
   study cutoff and a break `Recommendation`.
5. **Show**: the shell emits `engine://status` once a second; the dashboard
   and critter render it.

## Crate rules

| Crate              | May depend on               | Must not                                |
| ------------------ | --------------------------- | --------------------------------------- |
| `lockin-core`      | serde, thiserror            | I/O, clocks, OS APIs, network           |
| `lockin-sensors`   | core, OS crates             | disk, network, keep content past a call |
| `lockin-store`     | core, rusqlite              | network                                 |
| `lockin-telemetry` | core, (future) HTTPS client | IDs, content, exact values              |
| `src-tauri`        | all of the above            | business logic                          |

## Why this shape

- **Pure core** makes the science testable and agent-friendly: an agent can
  change the planner, run `cargo test -p lockin-core` in a second, and know.
- **Thin shell** keeps platform bugs isolated.
- **Typed IPC** (`lib/types.ts` mirrors Rust) keeps UI and engine in sync. Plan:
  generate with `tauri-specta` (see ADR-0001).

## Extending

- New signal → `.claude/skills/new-signal`
- New study mode / break → `.claude/skills/new-goal`
- Mobile eye tracking → separate app; would sync only derived fatigue scores
  over a local channel. Needs an ADR.
