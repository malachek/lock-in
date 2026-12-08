# Lock In — guide for AI agents (and humans)

Lock In is a cross-platform (macOS + Windows) desktop **study companion for
university students who are short on time** and want to min-max both studying
and sleep. It watches **content-free** activity signals, computes an
explainable focus score, suggests science-based breaks tuned to the study mode
(exam prep, problem sets, essays, mixed), and tells students when to stop for
the night because sleep will do more for their grade than another hour. A small
critter sits on screen as a co-work companion.

**North star:** overall performance beats sustained focus. We protect real
flow, break _before_ performance decays, and treat sleep as part of studying,
not the enemy of it.

**Who we build for:** a student the week before finals, juggling deadlines,
tempted to pull all-nighters. Design for that person: fast to set up, zero
guilt, honest about trade-offs, never preachy.

## Non-negotiables (read before every change)

1. **Privacy.** User data stays on the device and is deleted on a short
   schedule (48 h minute aggregates, 30 d daily summaries). We never capture
   screen pixels, keystroke values, window titles, URLs or file names. Only the
   bucketed, ID-free payload in `crates/lockin-telemetry` may leave the device,
   and only after opt-in. `./scripts/privacy-check.sh` enforces this in CI.
   Anything that changes what is collected, stored or sent needs an ADR in
   `docs/adr/` and a data-inventory update in `docs/privacy/data-inventory.md`.
2. **Logic in `lockin-core`, OS in the shell.** `crates/lockin-core` is pure:
   no I/O, no clock, no OS calls, deterministic, fully unit-tested. Tauri code
   in `apps/desktop/src-tauri` stays thin: wiring, windows, tray, IPC.
3. **Science-honest.** Engine defaults must cite their source in
   `docs/engine/science.md`. Don't invent numbers; if a value is a guess, say so
   in a comment and in the doc.
4. **Explainable.** Every score or suggestion must be explainable to the user
   (components, reasons). No opaque magic numbers in the UI.

## Repo map

| Path                      | What lives there                                                          |
| ------------------------- | ------------------------------------------------------------------------- |
| `crates/lockin-core`      | Focus score, study modes, sleep model, break planner, study planner (cutoff, day plan, spaced reviews) |
| `crates/lockin-sensors`   | OS probes → per-minute `ActivityWindow` (feature `os` for real probes)    |
| `crates/lockin-store`     | Local SQLite, migrations, retention purge, wipe                           |
| `crates/lockin-telemetry` | Opt-in anonymous bucketed metrics; allowlisted fields                     |
| `apps/desktop/src-tauri`  | Tauri 2 shell: engine loop, IPC commands, tray, windows                   |
| `apps/desktop/src`        | React UI: `dashboard/`, `critter/`, `lib/` (typed IPC + copy)             |
| `docs/`                   | VitePress docs hub: architecture, engine science, privacy, ADRs, workflow |
| `.claude/`                | Project agents, skills, hooks and plugin settings                         |

## Commands

```bash
pnpm install            # once
pnpm demo               # run the app with scripted data (1 s = 1 min)
pnpm dev                # run with real OS sensors
pnpm check              # everything CI runs: lint, types, tests, fmt, clippy
pnpm test               # frontend tests (vitest)
cargo test --workspace  # Rust tests
./scripts/privacy-check.sh
pnpm docs:dev           # docs site at localhost:5173
```

Linux dev needs the Tauri system deps (see `docs/workflow/setup.md`).

## How to work here (agent loop)

1. **Understand.** Read the relevant doc in `docs/` and the module header
   comments. For non-trivial features use `/feature-dev` (explore → plan →
   build → review).
2. **Plan small.** One PR = one concern, ideally < 400 changed lines. Write the
   plan in the PR description, not in new files.
3. **Test first where it's pure.** Engine changes start with a failing test in
   the same module (`#[cfg(test)] mod tests`). UI logic goes in pure functions
   (`critter/mood.ts`, `lib/copy.ts`) with vitest tests.
4. **Keep IPC types in sync.** Rust structs serialised to the webview have TS
   mirrors in `apps/desktop/src/lib/types.ts`. Change both in the same commit.
5. **Verify.** Run `pnpm check` and `./scripts/privacy-check.sh`. For UI
   changes, run `pnpm demo` and use the `tauri` MCP server to screenshot.
6. **Review.** Run `/code-review` and, for anything touching data,
   the `privacy-guardian` agent. Engine changes: the `cogsci-reviewer` agent.
7. **Ship.** Conventional commit, push a branch, open a PR with the template.

## Conventions

- Branches: `feat/…`, `fix/…`, `docs/…`, `chore/…`, `refactor/…`. Never commit to `main`.
- Commits: Conventional Commits (`feat(core): add incubation break`). Scopes:
  `core`, `sensors`, `store`, `telemetry`, `desktop`, `ui`, `critter`, `docs`, `ci`.
- Rust: `cargo fmt`, clippy clean with `-D warnings`, no `unsafe` (workspace lint),
  `thiserror` for errors in libs, no `unwrap()` outside tests.
- TS: strict mode, Biome for lint+format, no default exports, no `any`.
- User-facing copy lives in `apps/desktop/src/lib/copy.ts`. Kind, short, no guilt.
- Add a dependency only when it pays for itself; note why in the PR.
- Platform-specific code goes behind `#[cfg(target_os = "...")]` in
  `lockin-sensors` with a mock path that keeps tests running everywhere.

## Extending

- New activity signal → skill `/new-signal`.
- New study mode or break type → skill `/new-goal`.
- Architectural or privacy decision → skill `/new-adr`.
