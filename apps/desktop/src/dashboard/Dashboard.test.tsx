import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { mockStatus } from "../lib/engine";
import { Dashboard } from "./Dashboard";

afterEach(cleanup);

describe("Dashboard", () => {
  it("shows the score and keep-going state", () => {
    render(<Dashboard status={mockStatus} onChange={() => {}} />);
    expect(screen.getByLabelText("Focus score").textContent).toBe("72");
    expect(screen.getByText("You're locked in")).toBeTruthy();
  });

  it("offers a break when recommended", async () => {
    const onChange = vi.fn();
    render(
      <Dashboard
        status={{
          ...mockStatus,
          recommendation: {
            type: "break",
            kind: "wakeful_rest",
            minutes: 10,
            reason: "scheduled_block",
          },
        }}
        onChange={onChange}
      />,
    );
    fireEvent.click(screen.getByText("Start break"));
    await vi.waitFor(() => expect(onChange).toHaveBeenCalled());
  });

  it("shows tonight's study cutoff and exam reviews", () => {
    render(<Dashboard status={mockStatus} onChange={() => {}} />);
    expect(screen.getByText("10:15 PM")).toBeTruthy();
    expect(screen.getByText(/Exam in 5 days/)).toBeTruthy();
  });

  it("hides the break button at bedtime", () => {
    render(
      <Dashboard
        status={{
          ...mockStatus,
          recommendation: { type: "break", kind: "sleep", minutes: 0, reason: "sleep_cutoff" },
        }}
        onChange={() => {}}
      />,
    );
    expect(screen.getByText("Time to stop for tonight")).toBeTruthy();
    expect(screen.queryByText("Start break")).toBeNull();
  });

  it("asks for input permission only when the OS needs it", () => {
    render(<Dashboard status={mockStatus} onChange={() => {}} />);
    expect(screen.queryByText("Count key presses and clicks?")).toBeNull();
    cleanup();
    render(
      <Dashboard
        status={{ ...mockStatus, input_access: "needs_permission" }}
        onChange={() => {}}
      />,
    );
    expect(screen.getByText("Count key presses and clicks?")).toBeTruthy();
  });

  it("shows the exact shared payload on request", async () => {
    render(<Dashboard status={mockStatus} onChange={() => {}} />);
    fireEvent.click(screen.getByText("See exactly what's shared"));
    const pre = await screen.findByLabelText("Shared data preview");
    expect(pre.textContent).toContain('"score_decile": 7');
  });

  it("prefills the schedule from saved settings", () => {
    render(<Dashboard status={mockStatus} onChange={() => {}} />);
    expect((screen.getByLabelText("Usual wake time") as HTMLInputElement).value).toBe("08:00");
  });
});
