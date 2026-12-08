# Critter

The critter is a tiny, frameless, always-on-top window (`critter` in
`tauri.conf.json`) rendered by `apps/desktop/src/critter/`.

## Contract

- `moodFor(status) → Mood` (pure, tested) decides how it looks.
- `<Critter mood=… />` renders it. Swap the SVG for Rive/Lottie later without
  changing the contract.

| Mood        | When                                          |
| ----------- | --------------------------------------------- |
| `locked_in` | score ≥ 75, no break due                      |
| `working`   | default, or micro eye-rest due                |
| `nudging`   | a real break is due (bounces, shows a bubble) |
| `sleepy`    | low alertness, or past tonight's study cutoff |
| `resting`   | just came back from a break                   |

## Tone

Encouraging co-worker, never a nag. It should feel like studying next to a
friend in the library. Respect `prefers-reduced-motion`.

## Ideas

- Critter yawns as the study cutoff approaches.
- Critter "reads" during wakeful rest and closes its eyes with you.
- Drag it anywhere; remember its position.
