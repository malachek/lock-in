import { useEffect, useState } from "react";
import { engine, onStatus } from "./engine";
import type { Status } from "./types";

export function useStatus(): [Status | null, (s: Status) => void] {
  const [status, setStatus] = useState<Status | null>(null);
  useEffect(() => {
    engine.getStatus().then(setStatus);
    return onStatus(setStatus);
  }, []);
  return [status, setStatus];
}
