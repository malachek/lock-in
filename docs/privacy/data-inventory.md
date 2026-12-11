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
| `day`                              | local study day (before 5 AM counts as the previous day) |
| `avg_score`                        | 0–100, over active minutes |
| `active_minutes`                   | minutes with input |
| `breaks_suggested`, `breaks_taken` | counts             |

## On device: `settings` table (ADR-0004)

One JSON row:

| Field                     | Meaning                                         |
| ------------------------- | ----------------------------------------------- |
| `goal`                    | study mode                                      |
| `usual_wake_hour`         | local clock hour                                |
| `sleep_need_hours`        | personal sleep need                             |
| `exam`                    | next exam: study day number + start hour; dropped once past |
| `sleep_nights`            | logged hours + study day; expire after 14 days  |
| `telemetry_opt_in`        | bool, default false                             |
| `telemetry_last_sent_day` | last study day handed to the sink               |

## In memory only (never persisted)

Foreground app name (for categorising). Per-second key-down and click/scroll
**counts** before they are summed into the minute (never which key or where).

## Off device (opt-in): `AnonymousDailyMetrics`

`schema`, `app_version` (major.minor), `os_family`, `goal`, `score_decile`,
`active_hours_bucket` (0.5 h), `breaks_suggested_bucket` (0–4),
`break_acceptance_pct_bucket` (20 % steps), `sleep_debt_bucket` (whole hours, ≤ 10).
No user ID, device ID, install ID, timestamps or free text.
