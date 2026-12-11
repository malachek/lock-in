// TS mirrors of Rust types serialised over IPC.
// Source of truth: crates/lockin-core + apps/desktop/src-tauri/src/engine.rs.
// TODO(types): generate these with tauri-specta once the API settles (see ADR-0001).

/** Study modes. */
export type Goal = "mixed" | "memorize" | "problem_sets" | "writing";

export type BreakKind = "micro" | "movement" | "wakeful_rest" | "nap" | "incubation" | "sleep";

export type Reason =
  | "eye_rest"
  | "scheduled_block"
  | "performance_decline"
  | "max_block"
  | "sleep_cutoff";

export interface Exam {
  days_until: number;
  start_hour: number;
}

/** Whether keystroke/click counts are available (lockin-sensors InputAccess). */
export type InputAccess = "granted" | "needs_permission" | "unsupported";

/** Exactly what an opted-in daily record contains (lockin-telemetry). */
export interface AnonymousDailyMetrics {
  schema: number;
  app_version: string;
  os_family: "macos" | "windows" | "linux";
  goal: Goal;
  score_decile: number;
  active_hours_bucket: number;
  breaks_suggested_bucket: number;
  break_acceptance_pct_bucket: number;
  sleep_debt_bucket: number;
}

export interface FocusScore {
  value: number;
  engagement: number;
  productive: number;
  stability: number;
  flow: number;
}

export type Recommendation =
  | { type: "keep_going" }
  | { type: "break"; kind: BreakKind; minutes: number; reason: Reason };

export interface Status {
  goal: Goal;
  score: FocusScore;
  recommendation: Recommendation;
  minutes_since_break: number;
  alertness: number;
  sleep_debt_hours: number;
  recommended_bedtime: number;
  /** Stop studying by this local clock hour tonight. */
  study_cutoff: number;
  exam: Exam | null;
  /** Days from today (0 = today) to review before the exam. */
  review_days: number[];
  /** Usual wake time, local clock hour. */
  usual_wake_hour: number;
  sleep_need_hours: number;
  telemetry_opt_in: boolean;
  input_access: InputAccess;
  demo: boolean;
}
