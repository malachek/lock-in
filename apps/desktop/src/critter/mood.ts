// Maps engine status to a critter mood. Pure so it is trivially testable and
// so new moods/animations can be added without touching the engine.
import type { Status } from "../lib/types";

export type Mood = "locked_in" | "working" | "nudging" | "sleepy" | "resting";

export function moodFor(s: Status | null): Mood {
  if (!s) return "working";
  if (s.recommendation.type === "break") {
    if (s.recommendation.kind === "sleep") return "sleepy";
    return s.recommendation.kind === "micro" ? "working" : "nudging";
  }
  if (s.alertness < 0.3) return "sleepy";
  if (s.minutes_since_break < 2) return "resting";
  return s.score.value >= 75 ? "locked_in" : "working";
}
