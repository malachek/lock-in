import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { Dashboard } from "./dashboard/Dashboard";
import { useStatus } from "./lib/useStatus";
import "./styles.css";

function App() {
  const [status, setStatus] = useStatus();
  if (!status) return <p className="dashboard">Warming up…</p>;
  return <Dashboard status={status} onChange={setStatus} />;
}

const root = document.getElementById("root");
if (root)
  createRoot(root).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
