// Typed bridge to the Rust engine. Falls back to a mock when running in a plain
// browser (vite dev / tests), so UI work never needs the native shell.
import type { AnonymousDailyMetrics, Exam, Goal, Status } from "./types";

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
  usual_wake_hour: 8,
  sleep_need_hours: 8,
  telemetry_opt_in: false,
  input_access: "granted",
  demo: true,
};

export const mockMetrics: AnonymousDailyMetrics = {
  schema: 1,
  app_version: "0.1",
  os_family: "macos",
  goal: "memorize",
  score_decile: 7,
  active_hours_bucket: 3.5,
  breaks_suggested_bucket: 2,
  break_acceptance_pct_bucket: 80,
  sleep_debt_bucket: 2,
};

async function call<T>(
  cmd: string,
  args?: Record<string, unknown>,
  mock: unknown = mockStatus,
): Promise<T> {
  if (!isTauri) return mock as T;
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

export const engine = {
  getStatus: () => call<Status>("get_status"),
  setGoal: (goal: Goal) => call<Status>("set_goal", { goal }),
  setExam: (exam: Exam | null) => call<Status>("set_exam", { exam }),
  logSleep: (hours: number) => call<Status>("log_sleep", { hours }),
  setSchedule: (usualWakeHour: number, sleepNeedHours: number) =>
    call<Status>("set_schedule", { usualWakeHour, sleepNeedHours }),
  setTelemetry: (optIn: boolean) => call<Status>("set_telemetry", { optIn }),
  telemetryPreview: () => call<AnonymousDailyMetrics>("telemetry_preview", undefined, mockMetrics),
  requestInputAccess: () => call<Status>("request_input_access"),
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
