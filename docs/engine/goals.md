# Study modes & planner

## Modes

| Mode (`Goal`)                 | Block / max  | Break  | Break style  | Sleep weight |
| ----------------------------- | ------------ | ------ | ------------ | ------------ |
| Study day (`mixed`)           | 50 / 90 min  | 10 min | movement     | 0.6          |
| Exam prep (`memorize`)        | 35 / 60 min  | 10 min | wakeful rest | **1.0**      |
| Problem sets (`problem_sets`) | 70 / 105 min | 15 min | movement     | 0.6          |
| Essay writing (`writing`)     | 45 / 80 min  | 15 min | incubation   | 0.7          |

Low alertness shortens blocks: `target × (0.6 + 0.4 × adj)`, where `adj`
blends alertness in by the mode's sleep weight.

## Break planner (`planner.rs`)

Checked in order:

1. **Past tonight's study cutoff** → `Sleep` ("time to stop for tonight").
2. < 10 min since break → keep going (no nagging).
3. ≥ max block → break (`MaxBlock`), even in flow.
4. Score fell ≥ trigger points (after 20 min) → break (`PerformanceDecline`).
5. ≥ adjusted target and not in flow → break (`ScheduledBlock`).
6. Every 20 min → micro eye rest.

Break kind: nap if 13:00–16:00, sleep debt ≥ 2 h and alertness < 0.45;
otherwise the mode's style.

## Study planner (`study.rs`)

- **`sleep_cutoff`**: bedtime for the wake time (pulled earlier the night
  before an exam so you're up ≥ 2 h before it), minus a 30 min wind-down.
  Memorize mode adds 30 min sleep for consolidation.
- <a id="day-plan"></a>**`plan_day(from, cutoff, mode)`**: fills the time
  until the cutoff with blocks; every third break is a longer movement break.
- **`review_days(days_until)`**: expanding gaps (0, 1, 3, 7, …) ending the
  day before the exam.
