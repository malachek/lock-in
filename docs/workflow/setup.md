# Dev setup

## Prerequisites

- Node 22+ and pnpm 10 (`corepack enable`)
- Rust stable (`rustup`), plus `rustup component add rust-analyzer`
- **macOS:** Xcode Command Line Tools
- **Windows:** Microsoft C++ Build Tools + WebView2 (preinstalled on Windows 11)
- **Linux (dev/CI only):** `libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libxdo-dev libxss-dev`

## First run

```bash
pnpm install
pnpm demo        # scripted data, 1 s = 1 min, see breaks fire quickly
pnpm dev         # real sensors
pnpm check       # what CI runs
pnpm docs:dev    # this site
```

UI-only work: `pnpm --filter desktop dev` and open `localhost:1420`. The
IPC layer falls back to mock data in a plain browser.

## macOS permissions

Idle time and the foreground app name need no special permission. Key and
click _counts_ may need **Input Monitoring**; the dashboard asks only when
counts aren't flowing (ADR-0004). After granting it, reopen the app.

## Windows

Counts come from low-level input hooks; no prompt is needed.
