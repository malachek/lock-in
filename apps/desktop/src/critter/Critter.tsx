// The co-work critter. A single SVG whose expression changes with mood.
// Swap this for Rive/Lottie animations later; keep the `mood` prop contract.
import type { Mood } from "./mood";

const eyes: Record<Mood, string> = {
  locked_in: "M38 52 q6 -6 12 0 M70 52 q6 -6 12 0",
  working: "",
  nudging: "",
  sleepy: "M38 54 h12 M70 54 h12",
  resting: "M38 52 q6 6 12 0 M70 52 q6 6 12 0",
};

export function Critter({ mood, size = 120 }: { mood: Mood; size?: number }) {
  const bounce = mood === "nudging" ? "critter-bounce" : "critter-breathe";
  return (
    <svg
      viewBox="0 0 120 110"
      width={size}
      height={size}
      className={bounce}
      role="img"
      aria-label={`Critter is ${mood.replace("_", " ")}`}
    >
      <path d="M28 40 L22 12 L46 32 Z M92 40 L98 12 L74 32 Z" fill="#7a5cff" />
      <ellipse cx="60" cy="64" rx="44" ry="40" fill="#7a5cff" />
      <ellipse cx="60" cy="74" rx="26" ry="20" fill="#b9a8ff" />
      {eyes[mood] ? (
        <path d={eyes[mood]} stroke="#1e143c" strokeWidth="4" fill="none" strokeLinecap="round" />
      ) : (
        <>
          <circle cx="44" cy="52" r="8" fill="#fff" />
          <circle cx="76" cy="52" r="8" fill="#fff" />
          <circle cx={mood === "nudging" ? 46 : 44} cy="53" r="4" fill="#1e143c" />
          <circle cx={mood === "nudging" ? 78 : 76} cy="53" r="4" fill="#1e143c" />
        </>
      )}
      <path
        d={mood === "nudging" ? "M52 72 q8 8 16 0" : "M54 72 q6 4 12 0"}
        stroke="#1e143c"
        strokeWidth="3"
        fill="none"
        strokeLinecap="round"
      />
      {mood === "sleepy" && (
        <text x="92" y="24" fontSize="14" fill="#7a5cff">
          z
        </text>
      )}
    </svg>
  );
}
