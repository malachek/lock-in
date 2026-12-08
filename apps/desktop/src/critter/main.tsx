import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { headline } from "../lib/copy";
import { useStatus } from "../lib/useStatus";
import "../styles.css";
import { Critter } from "./Critter";
import { moodFor } from "./mood";

function CritterWindow() {
  const [status] = useStatus();
  const mood = moodFor(status);
  const showBubble = status?.recommendation.type === "break";
  return (
    // data-tauri-drag-region lets the user drag the frameless window anywhere.
    <div className="critter-root" data-tauri-drag-region>
      {showBubble && status && <div className="bubble">{headline(status.recommendation)}</div>}
      <Critter mood={mood} />
    </div>
  );
}

const root = document.getElementById("root");
if (root)
  createRoot(root).render(
    <StrictMode>
      <CritterWindow />
    </StrictMode>,
  );
