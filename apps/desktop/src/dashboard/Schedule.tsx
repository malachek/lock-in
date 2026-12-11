import { useState } from "react";
import { engine } from "../lib/engine";
import { dateInputFromDays, daysUntil, hourToTimeInput, timeInputToHour } from "../lib/time";
import type { Status } from "../lib/types";

/** Wake time, sleep need, next exam and last night's sleep. Saved locally. */
export function Schedule({ status, onChange }: { status: Status; onChange: (s: Status) => void }) {
  const now = new Date();
  const [wake, setWake] = useState(hourToTimeInput(status.usual_wake_hour));
  const [need, setNeed] = useState(String(status.sleep_need_hours));
  const [examDate, setExamDate] = useState(
    status.exam ? dateInputFromDays(status.exam.days_until, now) : "",
  );
  const [examTime, setExamTime] = useState(hourToTimeInput(status.exam?.start_hour ?? 9));
  const [slept, setSlept] = useState("");

  const saveSchedule = () => {
    const wakeHour = timeInputToHour(wake);
    const needHours = Number(need);
    if (wakeHour === null || !(needHours >= 4 && needHours <= 12)) return;
    engine.setSchedule(wakeHour, needHours).then(onChange);
  };

  const saveExam = (date: string, time: string) => {
    if (date === "") {
      engine.setExam(null).then(onChange);
      return;
    }
    const days = daysUntil(date, new Date());
    const start = timeInputToHour(time);
    if (days === null || start === null) return;
    engine.setExam({ days_until: days, start_hour: start }).then(onChange);
  };

  const logSleep = () => {
    const hours = Number(slept);
    if (slept === "" || !(hours >= 0 && hours <= 16)) return;
    engine.logSleep(hours).then((s) => {
      setSlept("");
      onChange(s);
    });
  };

  return (
    <section className="card">
      <h3>Your schedule</h3>
      <div className="form-grid">
        <label>
          Usual wake time
          <input
            type="time"
            value={wake}
            onChange={(e) => setWake(e.target.value)}
            onBlur={saveSchedule}
          />
        </label>
        <label>
          Sleep you need (h)
          <input
            type="number"
            min={4}
            max={12}
            step={0.5}
            value={need}
            onChange={(e) => setNeed(e.target.value)}
            onBlur={saveSchedule}
          />
        </label>
        <label>
          Next exam
          <input
            type="date"
            value={examDate}
            onChange={(e) => {
              setExamDate(e.target.value);
              saveExam(e.target.value, examTime);
            }}
          />
        </label>
        <label>
          Starts at
          <input
            type="time"
            value={examTime}
            disabled={examDate === ""}
            onChange={(e) => setExamTime(e.target.value)}
            onBlur={() => saveExam(examDate, examTime)}
          />
        </label>
        <label>
          Slept last night (h)
          <span className="inline">
            <input
              type="number"
              min={0}
              max={16}
              step={0.25}
              value={slept}
              onChange={(e) => setSlept(e.target.value)}
            />
            <button type="button" onClick={logSleep}>
              Log
            </button>
          </span>
        </label>
      </div>
    </section>
  );
}
