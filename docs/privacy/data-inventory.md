# Data inventory

Every persisted or transmitted field. If it isn't here, it must not exist.

## On device: `minutes` table (retention 48 h)

| Field            | Type  | Meaning                                       |
| ---------------- | ----- | --------------------------------------------- |
| `unix_minute`    | int   | minute timestamp (key)                        |
| `active_secs`    | 0–60  | seconds with input                            |
| `keystrokes`     | count | key-down events, never which keys             |
| `pointer_events` | count | clicks + scroll ticks                         |
| `app_switches`   | count | foreground app changes                        |
| `category`       | enum  | focus / communication / neutral / distracting |

## On device: `daily` table (retention 30 d)

| Field                              | Meaning            |
| ---------------------------------- | ------------------ |
| `day`                              | days since epoch   |
| `avg_score`                        | 0–100              |
| `active_minutes`                   | minutes with input |
| `breaks_suggested`, `breaks_taken` | counts             |

## In memory only (never persisted)

Foreground app name (for categorising), goal, exam date/time, sleep log,
wake time. _Roadmap: settings persistence will add goal, wake time, exam and
sleep hours to a local settings file; update this page when it lands._

## Off device (opt-in): `AnonymousDailyMetrics`

`schema`, `app_version` (major.minor), `os_family`, `goal`, `score_decile`,
`active_hours_bucket` (0.5 h), `breaks_suggested_bucket` (0–4),
`break_acceptance_pct_bucket` (20 % steps), `sleep_debt_bucket` (whole hours, ≤ 10).
No user ID, device ID, install ID, timestamps or free text.
