# Focus score

`FocusScore::compute(minutes)` returns 0–100 plus four components (each 0–1)
that the dashboard shows under "Why this score".

| Component    | Signal                                                                                             | Weight |
| ------------ | -------------------------------------------------------------------------------------------------- | ------ |
| Engagement   | share of seconds with input                                                                        | 0.25   |
| On-goal apps | category-weighted share of active minutes (study = 1, comms = 0.5, neutral = 0.3, distracting = 0) | 0.35   |
| Stability    | `1 − switches_per_min / 4`                                                                         | 0.25   |
| Flow         | longest unbroken study streak / 25 min                                                             | 0.15   |

The dashboard uses the last 30 minutes. The planner compares the last 10
minutes with the 10 before to detect a decline.

**Limits:** we can't see _what_ you do, so reading a PDF with no input looks
like low engagement. Mitigations on the roadmap: reading-app category hints,
optional eye-tracking signal from the mobile companion.
