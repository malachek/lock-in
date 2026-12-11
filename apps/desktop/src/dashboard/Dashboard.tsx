import { Critter } from "../critter/Critter";
import { moodFor } from "../critter/mood";
import { breakHowTo, examLabel, formatClock, goalLabel, headline, reasonLabel } from "../lib/copy";
import { engine } from "../lib/engine";
import type { Goal, Status } from "../lib/types";
import { InputPermission, SharingToggle } from "./Privacy";
import { Schedule } from "./Schedule";

const goals: Goal[] = ["mixed", "memorize", "problem_sets", "writing"];

function Meter({ label, value }: { label: string; value: number }) {
  const pct = Math.round(value * 100);
  return (
    <div className="meter">
      <span>{label}</span>
      <meter className="meter-track" min={0} max={100} value={pct} aria-label={label} />
      <span className="meter-value">{pct}%</span>
    </div>
  );
}

export function Dashboard({ status, onChange }: { status: Status; onChange: (s: Status) => void }) {
  const r = status.recommendation;
  return (
    <main className="dashboard">
      <header>
        <h1>Lock In</h1>
        {status.demo && <span className="pill">demo data</span>}
      </header>

      <section className="hero card">
        <Critter mood={moodFor(status)} size={96} />
        <div>
          <output className="score" aria-label="Focus score">
            {status.score.value}
          </output>
          <h2>{headline(r)}</h2>
          {r.type === "break" ? (
            <>
              <p className="muted">{reasonLabel[r.reason]}</p>
              <p>{breakHowTo[r.kind]}</p>
              {r.kind !== "sleep" && (
                <button type="button" onClick={() => engine.startBreak().then(onChange)}>
                  Start break
                </button>
              )}
            </>
          ) : (
            <p className="muted">{status.minutes_since_break} min since your last break</p>
          )}
        </div>
      </section>

      <InputPermission status={status} onChange={onChange} />

      <section className="card">
        <h3>Why this score</h3>
        <Meter label="Engagement" value={status.score.engagement} />
        <Meter label="On-goal apps" value={status.score.productive} />
        <Meter label="Stability" value={status.score.stability} />
        <Meter label="Flow" value={status.score.flow} />
      </section>

      <section className="card">
        <h3>What are you studying for?</h3>
        <div className="goals">
          {goals.map((g) => (
            <button
              type="button"
              key={g}
              aria-pressed={status.goal === g}
              onClick={() => engine.setGoal(g).then(onChange)}
            >
              {goalLabel[g]}
            </button>
          ))}
        </div>
      </section>

      <section className="card">
        <h3>Tonight</h3>
        <Meter label="Alertness" value={status.alertness} />
        <p>
          Stop studying by <strong>{formatClock(status.study_cutoff)}</strong> · Bed by{" "}
          <strong>{formatClock(status.recommended_bedtime)}</strong> · Sleep debt{" "}
          <strong>{status.sleep_debt_hours.toFixed(1)} h</strong>
        </p>
        {status.exam && (
          <p className="muted">
            {examLabel(status.exam.days_until)} · review on{" "}
            {status.review_days.map((d) => (d === 0 ? "today" : `day ${d}`)).join(", ")}
          </p>
        )}
      </section>

      <Schedule status={status} onChange={onChange} />

      <footer className="muted">
        <SharingToggle status={status} onChange={onChange} />
        Everything stays on this device and is deleted automatically.{" "}
        <button type="button" className="link" onClick={() => engine.wipeData().then(onChange)}>
          Delete my data now
        </button>
      </footer>
    </main>
  );
}
