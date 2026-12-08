import { describe, expect, it } from "vitest";
import { formatClock, headline } from "./copy";

describe("copy", () => {
  it("formats clock hours", () => {
    expect(formatClock(22.75)).toBe("10:45 PM");
    expect(formatClock(0)).toBe("12:00 AM");
    expect(formatClock(12.5)).toBe("12:30 PM");
  });

  it("builds headlines", () => {
    expect(headline({ type: "keep_going" })).toBe("You're locked in");
    expect(
      headline({ type: "break", kind: "wakeful_rest", minutes: 10, reason: "scheduled_block" }),
    ).toBe("Quiet rest · 10 min");
  });
});
