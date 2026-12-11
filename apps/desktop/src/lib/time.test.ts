import { describe, expect, it } from "vitest";
import { dateInputFromDays, daysUntil, hourToTimeInput, timeInputToHour } from "./time";

describe("time helpers", () => {
  it("round-trips clock hours through time inputs", () => {
    expect(hourToTimeInput(7.5)).toBe("07:30");
    expect(hourToTimeInput(23.75)).toBe("23:45");
    expect(timeInputToHour("07:30")).toBe(7.5);
    expect(timeInputToHour("")).toBeNull();
    expect(timeInputToHour("25:00")).toBeNull();
  });

  it("counts days to an exam on the local calendar", () => {
    const noon = new Date(2026, 11, 11, 12, 0);
    expect(daysUntil("2026-12-11", noon)).toBe(0);
    expect(daysUntil("2026-12-14", noon)).toBe(3);
    expect(daysUntil("2026-12-10", noon)).toBeNull();
    expect(daysUntil("nope", noon)).toBeNull();
  });

  it("treats the small hours as the previous study day", () => {
    const oneAm = new Date(2026, 11, 12, 1, 0);
    expect(daysUntil("2026-12-12", oneAm)).toBe(1);
    expect(dateInputFromDays(1, oneAm)).toBe("2026-12-12");
  });

  it("inverts daysUntil", () => {
    const now = new Date(2026, 11, 30, 9, 0);
    expect(dateInputFromDays(3, now)).toBe("2027-01-02");
    expect(daysUntil(dateInputFromDays(3, now), now)).toBe(3);
  });
});
