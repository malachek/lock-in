# 0001. Tauri 2 + Rust core + React UI

- Status: Accepted
- Date: 2026-12-08

## Context

Lock In runs all day on students' laptops (macOS + Windows), samples OS
activity every second, shows an always-on-top transparent critter, and must
be trustworthy about privacy. Battery and memory matter on student laptops.

## Decision

- **Tauri 2** (stable 2.13 at time of writing) for the shell: system webview,
  small installers (~5–10 MB), low idle RAM, tray + transparent always-on-top
  windows, capability-based permissions.
- **Rust** for the engine and OS access, split into small crates with a pure
  `lockin-core`.
- **React 19 + TypeScript + Vite** for UI, Biome for lint/format, Vitest for tests.
- TS mirrors of IPC types by hand for now; move to `tauri-specta` codegen once
  the API stabilises.

## Consequences

- Small, fast, secure-by-default app; Rust's type system guards the engine.
- Two languages to maintain; agents handle both well with LSP plugins.
- Webview differences (WebKit on macOS, WebView2 on Windows) need testing.
- A mobile companion can reuse `lockin-core` (Tauri 2 supports iOS/Android).

## Alternatives considered

- **Electron:** mature, one runtime everywhere, but ~100+ MB installs and
  much higher idle RAM for an always-on app; easier for Node-only teams.
- **Native (Swift + C#):** best OS integration, double the UI work.
- **Flutter desktop:** good UI, weaker OS-hook ecosystem, Dart-only core.
