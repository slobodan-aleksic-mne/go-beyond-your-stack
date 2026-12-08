#!/usr/bin/env bash
# Writes this project's Claude Code session logs to agent-logs/ as readable Markdown, without
# personal details (paths, names, emails, account ids, keys), as the submission rules require.
#
# Usage:  scripts/scrub-session-logs.sh [session-log-dir]
# Default dir: ~/.claude/projects/<this repo's absolute path with / replaced by ->
#
# Always read a few files in agent-logs/ afterwards before committing.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
src="${1:-$HOME/.claude/projects/$(sed 's#[/.]#-#g' <<<"$root")}"
out="$root/agent-logs"

if [ ! -d "$src" ]; then
  echo "No session logs found at: $src" >&2
  exit 1
fi

mkdir -p "$out"
rm -f "$out"/session-*.md "$out"/subagent-*.md
python3 "$root/scripts/session_logs.py" "$src" "$root" "$out"

if command -v gitleaks >/dev/null; then
  gitleaks dir --redact --no-banner "$out"
fi
echo "Read a few files, then commit agent-logs/."
