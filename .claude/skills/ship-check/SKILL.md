---

name: ship-check
description: Pre-PR gate. Run every check CI runs, the privacy guard, and the right review agents for the diff, then draft the PR description.
---

# Ship check

1. `pnpm check` and `./scripts/privacy-check.sh`. Fix failures; re-run only
   what failed.
2. Look at `git diff --stat main...HEAD`:
   - touches `crates/lockin-sensors|store|telemetry`, IPC, capabilities, or
     deps → run the `privacy-guardian` agent.
   - touches `crates/lockin-core` or `docs/engine` → run `cogsci-reviewer`.
   - touches UI → `pnpm demo`, screenshot via the `tauri` MCP server.
3. Run `/code-review` on the diff.
4. Draft the PR body from `.github/pull_request_template.md`. Include how you
   verified it and any follow-ups.
