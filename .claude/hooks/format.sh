#!/usr/bin/env bash
# PostToolUse hook: format the file Claude just edited. Never blocks.
set -u
file=$(python3 -c 'import json,sys; print(json.load(sys.stdin).get("tool_input",{}).get("file_path",""))' 2>/dev/null)
[ -z "${file:-}" ] || [ ! -f "$file" ] && exit 0
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
case "$file" in
  *.rs) rustfmt --edition 2021 "$file" >/dev/null 2>&1 ;;
  *.ts|*.tsx|*.js|*.json|*.css) pnpm exec biome check --write "$file" >/dev/null 2>&1 ;;
esac
exit 0
