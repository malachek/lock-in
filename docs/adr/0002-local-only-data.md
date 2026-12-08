# 0002. Local-only data, short retention, opt-in bucketed metrics

- Status: Accepted
- Date: 2026-12-08

## Context

Activity tracking is sensitive. Students won't trust a tool that might expose
what they read or how little they slept. We still want aggregate signals to
tune the engine's defaults.

## Decision

- Collect only content-free signals (counts, idle, app category).
- Store per-minute aggregates 48 h and daily summaries 30 d, then purge with
  secure delete. One-click wipe.
- Optionally send a daily, bucketed, ID-free record (`lockin-telemetry`),
  opt-in only, with an allowlisted schema.
- Enforce with tests, `scripts/privacy-check.sh`, CSP, capabilities and CODEOWNERS.

## Consequences

- No cloud sync or cross-device history (by design).
- Personalisation must happen on-device.
- Some features (e.g. "what were you reading?") are permanently out of scope.

## Alternatives considered

- Cloud accounts with encrypted sync: more features, much higher trust cost.
- Differential privacy on telemetry: worth revisiting if fields grow.
