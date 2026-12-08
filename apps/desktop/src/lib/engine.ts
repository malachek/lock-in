// Typed bridge to the Rust engine. Falls back to a mock when running in a plain
// browser (vite dev / tests), so UI work never needs the native shell.
import type { Exam, Goal, Status } from "./types";

const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export const mockStatus: Status = {
  goal: "memorize",
  score: { value: 72, engagement: 0.8, productive: 0.7, stability: 0.75, flow: 0.5 },
  recommendation: { type: "keep_going" },
  minutes_since_break: 34,
  alertness: 0.68,
  sleep_debt_hours: 2.5,
  recommended_bedtime: 22.75,
  study_cutoff: 22.25,
  exam: { days_until: 5, start_hour: 9 },
  review_days: [0, 1, 3, 4],
  demo: true,
};

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri) return mockStatus as T;
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

export const engine = {
  getStatus: () => call<Status>("get_status"),
  setGoal: (goal: Goal) => call<Status>("set_goal", { goal }),
  setExam: (exam: Exam | null) => call<Status>("set_exam", { exam }),
  logSleep: (hours: number) => call<Status>("log_sleep", { hours }),
  startBreak: () => call<Status>("start_break"),
  wipeData: () => call<Status>("wipe_data"),
};

/** Subscribe to the 1 Hz status stream. Returns an unsubscribe function. */
export function onStatus(cb: (s: Status) => void): () => void {
  if (!isTauri) {
    cb(mockStatus);
    return () => {};
  }
  let unlisten: (() => void) | undefined;
  let cancelled = false;
  import("@tauri-apps/api/event").then(({ listen }) =>
    listen<Status>("engine://status", (e) => cb(e.payload)).then((u) => {
      if (cancelled) u();
      else unlisten = u;
    }),
  );
  return () => {
    cancelled = true;
    unlisten?.();
  };
}
