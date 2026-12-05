#!/usr/bin/env bash
# PostToolUse: format the file Claude just edited. Never blocks.
set -uo pipefail

command -v jq >/dev/null || exit 0   # protect-files.sh reports a missing jq
input="$(cat)"
path="$(jq -r '.tool_input.file_path // ""' <<<"$input")"
[ -z "$path" ] || [ ! -f "$path" ] && exit 0

root="$CLAUDE_PROJECT_DIR"

case "$path" in
  *.rs)
    if [ -f "$root/backend/Cargo.toml" ] && command -v cargo >/dev/null; then
      cargo fmt --manifest-path "$root/backend/Cargo.toml" >/dev/null 2>&1
    fi ;;
  "$root"/frontend/*.ts | "$root"/frontend/*.tsx | "$root"/frontend/*.css | "$root"/frontend/*.json)
    if [ -x "$root/frontend/node_modules/.bin/prettier" ]; then
      "$root/frontend/node_modules/.bin/prettier" --write "$path" >/dev/null 2>&1
    fi ;;
esac

exit 0
