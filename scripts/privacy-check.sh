#!/usr/bin/env bash
# Privacy guard rails, run in CI and by agents before every PR.
# Fails if code drifts toward collecting content or sending data off-device.
# See docs/privacy/architecture.md. Exceptions need an ADR + an entry below.
set -euo pipefail
cd "$(dirname "$0")/.."
fail=0
err() { echo "privacy-check: $*" >&2; fail=1; }

# 1. Network clients may only appear in lockin-telemetry.
for crate in reqwest ureq hyper surf isahc attohttpc; do
  hits=$(grep -rlE "^\s*$crate\s*=" --include Cargo.toml . | grep -v '^./crates/lockin-telemetry/' | grep -v '/target/' || true)
  [ -n "$hits" ] && err "network crate '$crate' outside lockin-telemetry: $hits"
done

# 2. No screen capture / keylogging-content crates anywhere.
for crate in screenshots xcap scrap captrs rdev device_query willhook inputbot; do
  hits=$(grep -rlE "^\s*$crate\s*=" --include Cargo.toml . | grep -v '/target/' || true)
  [ -n "$hits" ] && err "content-capture crate '$crate' found: $hits"
done

# 2b. Input code may count events but never read which key or where (ADR-0004).
if grep -rnE "KBDLLHOOKSTRUCT|MSLLHOOKSTRUCT|CGEventTapCreate|CGEventGetIntegerValueField|KeyboardGetUnicodeString|\*\s*lparam|lparam\s*as\s*\*" crates/lockin-sensors/src ; then
  err "input code reads event contents; only counts are allowed"
fi

# 3. Window titles must never be stored or emitted.
if grep -rnE "\.title\b" crates/lockin-sensors/src crates/lockin-store/src crates/lockin-telemetry/src 2>/dev/null | grep -v '^\s*//' ; then
  err "window title referenced in sensors/store/telemetry"
fi

# 4. Frontend must not call the network directly.
if grep -rnE "\bfetch\(|XMLHttpRequest|WebSocket\(" apps/desktop/src --include '*.ts' --include '*.tsx' ; then
  err "network call in frontend; route through the Rust telemetry crate"
fi

# 5. Tauri capabilities: no http/shell/fs plugins without review.
if grep -nE '"(http|shell|fs):' apps/desktop/src-tauri/capabilities/*.json ; then
  err "broad capability granted; needs privacy ADR"
fi

[ $fail -eq 0 ] && echo "privacy-check: ok"
exit $fail
