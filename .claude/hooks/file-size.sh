#!/usr/bin/env bash
# PostToolUse: warn Claude when an edited source file passes 150 lines.
# Rust: lines before the #[cfg(test)] module are counted, so tests don't count.
# Exit 2 sends the message to Claude; the edit itself is kept.
set -uo pipefail

command -v jq >/dev/null || exit 0   # protect-files.sh reports a missing jq
input="$(cat)"
path="$(jq -r '.tool_input.file_path // ""' <<<"$input")"
[ -f "$path" ] || exit 0

case "$path" in
  */frontend/src/api/generated/* | */frontend/src/components/ui/* | */mocks/* | */backend/tests/*) exit 0 ;;
  *.rs)
    lines="$(awk '/^#\[cfg\(test\)\]/{exit} {n++} END{print n+0}' "$path")" ;;
  *.ts | *.tsx)
    lines="$(wc -l <"$path" | tr -d ' ')" ;;
  *) exit 0 ;;
esac

if [ "$lines" -gt 150 ]; then
  echo "structure rule: $path has $lines lines (limit 150, tests excluded). Split it by responsibility or by entity (see AGENTS.md, 'File size and splitting') before adding more." >&2
  exit 2
fi
exit 0
