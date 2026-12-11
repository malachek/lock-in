// Local-time helpers for form inputs. Pure, so they're easy to test.

/** Mirrors `lockin_core::study::DAY_ROLLOVER_H`: before 5 AM is still "yesterday". */
export const DAY_ROLLOVER_H = 5;

/** 7.5 → "07:30" for `<input type="time">`. */
export function hourToTimeInput(hour: number): string {
  const total = Math.round(hour * 60) % (24 * 60);
  const h = Math.floor(total / 60);
  const m = total % 60;
  return `${h.toString().padStart(2, "0")}:${m.toString().padStart(2, "0")}`;
}

/** "07:30" → 7.5; null if the input is empty or malformed. */
export function timeInputToHour(value: string): number | null {
  const m = /^(\d{1,2}):(\d{2})$/.exec(value);
  if (!m) return null;
  const h = Number(m[1]);
  const min = Number(m[2]);
  if (h > 23 || min > 59) return null;
  return h + min / 60;
}

function studyDate(now: Date): Date {
  const d = new Date(now.getTime() - DAY_ROLLOVER_H * 3_600_000);
  return new Date(d.getFullYear(), d.getMonth(), d.getDate());
}

function dateInputToLocal(value: string): Date | null {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
  if (!m) return null;
  return new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]));
}

/** Whole study days from `now` to a "YYYY-MM-DD" date; null if past or invalid. */
export function daysUntil(value: string, now: Date): number | null {
  const target = dateInputToLocal(value);
  if (!target) return null;
  const days = Math.round((target.getTime() - studyDate(now).getTime()) / 86_400_000);
  return days >= 0 ? days : null;
}

/** Inverse of `daysUntil`, for showing a saved exam in a date input. */
export function dateInputFromDays(days: number, now: Date): string {
  const d = studyDate(now);
  d.setDate(d.getDate() + days);
  const mm = (d.getMonth() + 1).toString().padStart(2, "0");
  const dd = d.getDate().toString().padStart(2, "0");
  return `${d.getFullYear()}-${mm}-${dd}`;
}
