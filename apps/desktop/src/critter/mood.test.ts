import { describe, expect, it } from "vitest";
import { mockStatus } from "../lib/engine";
import { moodFor } from "./mood";

describe("moodFor", () => {
  it("nudges on a real break", () => {
    expect(
      moodFor({
        ...mockStatus,
        recommendation: { type: "break", kind: "movement", minutes: 15, reason: "scheduled_block" },
      }),
    ).toBe("nudging");
  });

  it("is sleepy when alertness is low", () => {
    expect(moodFor({ ...mockStatus, alertness: 0.2 })).toBe("sleepy");
  });

  it("is locked in with a high score", () => {
    expect(moodFor({ ...mockStatus, score: { ...mockStatus.score, value: 90 } })).toBe("locked_in");
  });

  it("gets sleepy at the study cutoff", () => {
    expect(
      moodFor({
        ...mockStatus,
        recommendation: { type: "break", kind: "sleep", minutes: 0, reason: "sleep_cutoff" },
      }),
    ).toBe("sleepy");
  });
});
