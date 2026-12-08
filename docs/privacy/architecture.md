# Privacy architecture

**Promise to students:** what you study, read, or type never leaves your
laptop. Lock In keeps only counts and categories, deletes them quickly, and
shares nothing unless you opt in, and even then only coarse, anonymous numbers.

## Layers

| Layer                               | Holds                                               | Lifetime            | Leaves device?   |
| ----------------------------------- | --------------------------------------------------- | ------------------- | ---------------- |
| OS probe (`Sample`)                 | idle flag, counts, foreground app _name_            | ~1 s, memory only   | Never            |
| Minute aggregate (`ActivityWindow`) | active secs, key/pointer counts, switches, category | **48 h** on disk    | Never            |
| Daily summary                       | avg score, active minutes, breaks suggested/taken   | **30 days** on disk | Never            |
| Anonymous metrics                   | bucketed daily values, no IDs                       | sent once, opt-in   | Yes, if opted in |

## Guarantees and how they're enforced

| Guarantee                                   | Enforcement                                                                |
| ------------------------------------------- | -------------------------------------------------------------------------- |
| No screen capture, key values, titles, URLs | No such fields exist; `privacy-check.sh` bans capture crates and title use |
| Persisted shape is fixed                    | Allowlist test in `features.rs`                                            |
| Retention                                   | `Store::purge` on startup + hourly; test `purge_respects_retention`        |
| Deleted rows aren't recoverable             | `PRAGMA secure_delete=ON`                                                  |
| User can wipe everything                    | `wipe_data` command, "Delete my data now" in the dashboard                 |
| Only allowlisted, bucketed telemetry        | `ALLOWED_FIELDS` + tests in `lockin-telemetry`                             |
| No network outside telemetry                | `privacy-check.sh` + CSP in `tauri.conf.json`                              |
| Least-privilege webview                     | `capabilities/default.json`, no http/shell/fs                              |
| No IDs server-side                          | Payload has no ID; server must not log IPs (to be specified with the sink) |

## Changing any of this

Write an ADR (`/new-adr`), update the [data inventory](./data-inventory), and
get the `privacy-guardian` agent's review plus a human approval (CODEOWNERS).
