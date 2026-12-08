# Lock In

**Study smarter. Sleep enough.** A desktop study companion for university
students who are short on time. Lock In tracks *how* you're focusing (never
*what* you're doing), suggests the right break at the right moment for what
you're studying, tells you when to stop for the night, and keeps a small
critter on screen to study with you.

- macOS + Windows (Tauri 2, Rust engine, React UI)
- Private by design: data stays on your laptop and is deleted in 48 h / 30 d
- Built to be extended by AI agents safely: see [CLAUDE.md](./CLAUDE.md)

![Dashboard in demo mode](./docs/public/demo-dashboard.png)

## Quick start

```bash
pnpm install
pnpm demo      # scripted data, 1 second = 1 minute
pnpm check     # lint, types, tests, fmt, clippy (what CI runs)
pnpm docs:dev  # docs hub
```

Prerequisites and platform notes: [docs/workflow/setup.md](./docs/workflow/setup.md).

## Layout

```text
apps/desktop/          Tauri 2 app (src-tauri = Rust shell, src = React UI)
crates/lockin-core     pure engine: score, study modes, breaks, sleep, study planner
crates/lockin-sensors  OS probes → content-free per-minute aggregates
crates/lockin-store    local SQLite with retention + wipe
crates/lockin-telemetry opt-in, bucketed, ID-free metrics
docs/                  VitePress docs hub (architecture, science, privacy, ADRs, workflow)
.claude/               agents, skills, hooks, plugin settings for Claude Code
.github/               CI, release, docs deploy, @claude workflow, templates
scripts/privacy-check.sh  privacy guard rails (CI-enforced)
```

## Docs

Start with [Vibe-coding with agents](./docs/workflow/vibe-coding.md), then
[Architecture](./docs/architecture/overview.md) and
[The science](./docs/engine/science.md).
