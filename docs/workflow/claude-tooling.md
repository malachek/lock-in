# Claude Code tooling

What's configured in the repo, and why. Researched December 2026.

## Plugins (`.claude/settings.json` → `enabledPlugins`)

All from Anthropic's official marketplace `claude-plugins-official`. Enabling
in project settings turns them on for everyone; each person installs once per
clone:

```bash
claude plugin marketplace add anthropics/claude-plugins-official   # first time only
for p in rust-analyzer-lsp typescript-lsp feature-dev code-review pr-review-toolkit \
         security-guidance commit-commands frontend-design claude-md-management context7; do
  claude plugin install "$p@claude-plugins-official" --scope project
done
```

| Plugin                 | Why it's here                                                                                                    |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------- |
| `rust-analyzer-lsp`    | Real Rust diagnostics/go-to-def for agents (needs `rust-analyzer` on PATH: `rustup component add rust-analyzer`) |
| `typescript-lsp`       | Same for the React UI (needs `typescript-language-server`)                                                       |
| `feature-dev`          | Explore → architect → build → review workflow for features                                                       |
| `code-review`          | Multi-agent, confidence-scored PR review                                                                         |
| `pr-review-toolkit`    | Focused reviewers: tests, error handling, types, comments                                                        |
| `security-guidance`    | Flags injection/secrets/unsafe patterns on edits                                                                 |
| `commit-commands`      | Conventional commits, push, PR helpers                                                                           |
| `frontend-design`      | Keeps the dashboard and critter UI distinctive, not generic                                                      |
| `claude-md-management` | Keeps CLAUDE.md accurate as the code changes                                                                     |
| `context7`             | Up-to-date docs for Tauri 2, React 19, rusqlite, etc.                                                            |

Considered, not enabled by default: `playwright` (web E2E; Tauri MCP covers
the app), `github` MCP (`gh` CLI is enough), `hookify` (add when you find a
behaviour to block), `code-simplifier`, `claude-security` (run before a
public release).

## MCP servers (`.mcp.json`)

| Server                                                                                  | Why                                                                                                                                           |
| --------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `tauri` — `@hypothesi/tauri-mcp-server` + `tauri-plugin-mcp-bridge` (debug builds only) | Lets Claude screenshot, click, read the DOM, and watch IPC in the _running_ app. Start the app with `pnpm demo`, then ask Claude to drive it. |

Optional connectors you already have on claude.ai: **Figma** (critter and UI
design), **Google Calendar** (later: exam import design).

## Project agents (`.claude/agents/`)

- `privacy-guardian` — reviews diffs for collection/storage/egress regressions.
- `cogsci-reviewer` — checks engine changes against the science and student wellbeing.

## Project skills (`.claude/skills/`)

`/new-signal`, `/new-goal`, `/new-adr`, `/ship-check`.

## Hooks

`PostToolUse` on edits runs `.claude/hooks/format.sh` (rustfmt / Biome) so
agent edits are always formatted.

## Permissions

Common build/test commands are pre-allowed; `git push`, `cargo add` and
`pnpm add` ask first; force-push, reading `.env*` and local databases are denied.
