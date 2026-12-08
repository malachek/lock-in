# Vibe-coding Lock In with AI agents

The repo is set up so an AI agent (Claude Code first, others via `AGENTS.md`)
can ship safe changes with little hand-holding, while a human stays in charge
of product, privacy and merges.

## Roles

| Who               | Owns                                                                                            |
| ----------------- | ----------------------------------------------------------------------------------------------- |
| **You (human)**   | Product direction, issue writing, accepting ADRs, merging PRs, anything privacy-sensitive       |
| **Builder agent** | Implementing an issue on a branch, tests, docs, PR                                              |
| **Review agents** | `/code-review`, `pr-review-toolkit`, `privacy-guardian`, `cogsci-reviewer`, `security-guidance` |
| **CI**            | The final word on lint, types, tests, privacy check, cross-platform build                       |

## The loop

```text
 idea ─► issue (Feature template: student story + "done when")
        │
        ▼
 branch feat/… ─► /feature-dev  (explore → plan → build)
        │           ├─ tests first in lockin-core / pure TS
        │           └─ PostToolUse hook auto-formats every edit
        ▼
 /ship-check ─► pnpm check · privacy-check · review agents · /code-review
        │
        ▼
 PR (template) ─► CI (Linux full + macOS/Windows engine) ─► human review ─► squash-merge
        │
        ▼
 tag vX.Y.Z ─► Release workflow builds macOS + Windows installers (draft)
```

## Rules of thumb that keep vibe-coding safe

1. **Small PRs.** One concern, < 400 lines. Agents do better and reviews stay honest.
2. **Write the issue's "done when" as tests.** Then let the agent go.
3. **Logic goes in `lockin-core`.** If an agent puts a decision in React or
   in `src-tauri`, ask it to move it.
4. **Never let an agent widen data collection without an ADR.** CI will
   usually catch it; CODEOWNERS makes sure you see it.
5. **Use demo mode.** `pnpm demo` makes a minute last a second so agents (and
   you) can see breaks fire. The `tauri` MCP server lets Claude screenshot and
   click the running app.
6. **Keep CLAUDE.md current.** Run `/claude-md-management` (plugin) after big
   changes so the next session starts with the right context.
7. **Parallel work:** run separate agents in separate git worktrees
   (`claude --worktree` or `git worktree add`) on separate issues.
8. **Trigger from GitHub:** comment `@claude` on an issue or PR (Claude
   workflow) to have it work in CI.

## Branching & commits

- `main` is protected: PR + green CI + 1 review. Squash-merge.
- Branches: `feat/`, `fix/`, `docs/`, `chore/`, `refactor/`.
- Conventional Commits with scopes (`core`, `sensors`, `store`, `telemetry`,
  `desktop`, `ui`, `critter`, `docs`, `ci`).
- Release by tagging `vX.Y.Z` on `main`.

## Definition of done

- [ ] Tests pin the behaviour (Rust unit tests or vitest)
- [ ] `pnpm check` + `./scripts/privacy-check.sh` green
- [ ] Docs updated (science row, data inventory, or ADR when relevant)
- [ ] UI changes screenshotted from `pnpm demo`
- [ ] Review agents run; findings fixed or explained in the PR
