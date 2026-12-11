import { useState } from "react";
import { inputAccessCopy, telemetryCopy } from "../lib/copy";
import { engine } from "../lib/engine";
import type { AnonymousDailyMetrics, Status } from "../lib/types";

/** Shown only when macOS needs Input Monitoring for key/click counts. */
export function InputPermission({
  status,
  onChange,
}: {
  status: Status;
  onChange: (s: Status) => void;
}) {
  const [asked, setAsked] = useState(false);
  if (status.input_access !== "needs_permission") return null;
  return (
    <section className="card">
      <h3>{inputAccessCopy.title}</h3>
      <p className="muted">{inputAccessCopy.body}</p>
      <button
        type="button"
        onClick={() =>
          engine.requestInputAccess().then((s) => {
            setAsked(true);
            onChange(s);
          })
        }
      >
        {inputAccessCopy.button}
      </button>
      {asked && <p className="muted">{inputAccessCopy.after}</p>}
    </section>
  );
}

/** Opt-in toggle for anonymous stats, with the exact payload on demand. */
export function SharingToggle({
  status,
  onChange,
}: {
  status: Status;
  onChange: (s: Status) => void;
}) {
  const [preview, setPreview] = useState<AnonymousDailyMetrics | null>(null);
  return (
    <div className="sharing">
      <label>
        <input
          type="checkbox"
          checked={status.telemetry_opt_in}
          onChange={(e) => engine.setTelemetry(e.target.checked).then(onChange)}
        />{" "}
        {telemetryCopy.label}
      </label>
      <p className="muted">{telemetryCopy.detail}</p>
      <button
        type="button"
        className="link"
        onClick={() => (preview ? setPreview(null) : engine.telemetryPreview().then(setPreview))}
      >
        {telemetryCopy.preview}
      </button>
      {preview && (
        <output aria-label="Shared data preview">
          <pre>{JSON.stringify(preview, null, 2)}</pre>
        </output>
      )}
    </div>
  );
}
