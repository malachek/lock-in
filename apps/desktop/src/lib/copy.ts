// All user-facing strings for breaks live here so tone stays consistent and
// can be localised later. Keep them kind, short, and science-honest.
import type { BreakKind, Goal, Reason, Recommendation } from "./types";

export const goalLabel: Record<Goal, string> = {
  mixed: "Study day",
  memorize: "Exam prep",
  problem_sets: "Problem sets",
  writing: "Essay writing",
};

export const breakLabel: Record<BreakKind, string> = {
  micro: "Eye rest",
  movement: "Move around",
  wakeful_rest: "Quiet rest",
  nap: "Power nap",
  incubation: "Step away",
  sleep: "Bedtime",
};

export const breakHowTo: Record<BreakKind, string> = {
  micro: "Look at something 20 feet away for 20 seconds.",
  movement: "Stand up, stretch, refill your water. No phone.",
  wakeful_rest: "Close your eyes and let your mind wander. No new input helps memories settle.",
  nap: "Lie down for up to 20 minutes. Set an alarm so you don't hit deep sleep.",
  incubation: "Walk away from the draft. Ideas often show up when you stop pushing.",
  sleep:
    "Sleep locks in what you studied today. Another hour now is worth less than the sleep it costs.",
};

export const reasonLabel: Record<Reason, string> = {
  eye_rest: "20-20-20 eye check",
  scheduled_block: "You've finished a solid block",
  performance_decline: "Your focus is dipping",
  max_block: "You've been in flow a long time. Bank it.",
  sleep_cutoff: "It's past your study cutoff",
};

export function headline(r: Recommendation): string {
  if (r.type === "keep_going") return "You're locked in";
  if (r.kind === "sleep") return "Time to stop for tonight";
  return `${breakLabel[r.kind]} · ${r.minutes} min`;
}

export function formatClock(hour: number): string {
  const h = Math.floor(hour) % 24;
  const m = Math.round((hour - Math.floor(hour)) * 60);
  const suffix = h >= 12 ? "PM" : "AM";
  const h12 = h % 12 === 0 ? 12 : h % 12;
  return `${h12}:${m.toString().padStart(2, "0")} ${suffix}`;
}

export function examLabel(daysUntil: number): string {
  if (daysUntil === 0) return "Exam today";
  if (daysUntil === 1) return "Exam tomorrow";
  return `Exam in ${daysUntil} days`;
}

export const inputAccessCopy = {
  title: "Count key presses and clicks?",
  body: "Lock In only counts how many, never which keys or where you click. macOS calls this Input Monitoring. Without it, focus is estimated from idle time alone.",
  button: "Allow on this Mac",
  after:
    "If nothing changed, turn on Lock In in System Settings › Privacy & Security › Input Monitoring, then reopen the app.",
};

export const telemetryCopy = {
  label: "Share anonymous daily stats to help tune break timing",
  detail:
    "Off by default. One coarse, bucketed record per day. No account, no device ID, no app names, no times.",
  preview: "See exactly what's shared",
};
