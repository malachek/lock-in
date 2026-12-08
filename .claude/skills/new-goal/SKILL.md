---

name: new-goal
description: Add a new study mode (Goal) or break type to the focus engine, with profile parameters, copy, critter behaviour and tests.
---

# Add a goal or break type

**Goal:**

1. Add the variant to `Goal` in `crates/lockin-core/src/goals.rs` with a
   `GoalProfile`. Cite every parameter in `docs/engine/science.md` or mark it
   as a tunable guess.
2. Extend `profiles_are_sane` and add a behaviour test in `planner.rs`.
3. If it changes sleep planning, update `SleepModel::recommended_bedtime` and
   its tests.
4. Add the TS literal to `Goal` in `apps/desktop/src/lib/types.ts`, a label in
   `copy.ts`, and the button list in `Dashboard.tsx`.
5. Document it in `docs/engine/goals.md`.

**Break type:**

1. Add to `BreakKind` and pick it in `BreakPlanner::pick_kind` with a test.
2. Add label + how-to text in `copy.ts` (kind, one sentence, actionable).
3. Decide the critter mood in `critter/mood.ts` and test it.

Finish with `pnpm check` and the `cogsci-reviewer` agent.
