---

name: new-signal
description: Add a new content-free activity signal (e.g. scroll rate, meeting detection) end to end, from OS probe to score, with privacy review.
---

# Add an activity signal

1. **Justify it.** Write 2–3 lines: what it measures, why it predicts focus or
   fatigue (cite in `docs/engine/science.md`), and why it carries no content.
   If it could carry content, stop and run `/new-adr` first.
2. **Probe** (`crates/lockin-sensors`):
   - Add the transient field to `Sample`.
   - Implement it in `system.rs` behind `#[cfg(target_os = ...)]` for macOS
     and Windows; return a neutral value elsewhere.
   - Extend `MockSource` scripts and add an aggregator test.
3. **Aggregate:** if it must be stored, add a field to `ActivityWindow` in
   `crates/lockin-core/src/features.rs`, update the allowlist test there, and
   add a row to `docs/privacy/data-inventory.md` with retention.
4. **Use it:** wire it into `score.rs` (new component + weight) or
   `planner.rs`. Add tests showing the behaviour change.
5. **Expose it:** update `Status`/TS mirrors in `apps/desktop/src/lib/types.ts`
   and the "Why this score" card if it's a score component.
6. **Verify:** `pnpm check`, `./scripts/privacy-check.sh`, then run the
   `privacy-guardian` and `cogsci-reviewer` agents.
