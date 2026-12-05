#!/usr/bin/env bash
# Copies Claude Code session logs for this project into agent-logs/ and removes personal details
# (home paths, username, emails, API-key-like strings), as the submission rules require.
#
# Usage:  scripts/scrub-session-logs.sh [session-log-dir]
# Default dir: ~/.claude/projects/<this repo's absolute path with / replaced by ->
#
# Always open a few files in agent-logs/ afterwards and check them by eye before committing.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
default_dir="$HOME/.claude/projects/$(sed 's#[/.]#-#g' <<<"$root")"
src="${1:-$default_dir}"
out="$root/agent-logs"

if [ ! -d "$src" ]; then
  echo "No session logs found at: $src" >&2
  echo "Pass the folder explicitly: scripts/scrub-session-logs.sh ~/.claude/projects/<folder>" >&2
  exit 1
fi

mkdir -p "$out"
count=0

# perl behaves the same on macOS and Linux (BSD sed lacks \b and case-insensitive matching).
export SCRUB_ROOT="$root" SCRUB_HOME="$HOME" SCRUB_USER="$(id -un)" SCRUB_EMAIL="$(git config user.email || true)"
for file in "$src"/*.jsonl; do
  [ -e "$file" ] || continue
  perl -pe '
    s/\Q$ENV{SCRUB_ROOT}\E/<repo>/g;
    s/\Q$ENV{SCRUB_HOME}\E/~/g;
    s#/(Users|home)/\Q$ENV{SCRUB_USER}\E\b#~#g;
    s/\Q$ENV{SCRUB_EMAIL}\E/<email>/g if length $ENV{SCRUB_EMAIL};
    s/[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/<email>/g;
    s/\b\Q$ENV{SCRUB_USER}\E\b/<user>/g;
    s/\b(sk|pk|rk)-[A-Za-z0-9_-]{16,}/<redacted-key>/g;
    s/((?:api[_-]?key|token|secret|password)"?\s*[:=]\s*"?)[^"\s,}]+/$1<redacted>/gi;
  ' "$file" >"$out/$(basename "$file")"
  count=$((count + 1))
done

echo "Scrubbed $count session log(s) into agent-logs/."

# Final check: fail if anything personal is still there.
leftovers="$(grep -lE "${HOME}|/(Users|home)/${SCRUB_USER}/|[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+[.][A-Za-z]{2,}" "$out"/*.jsonl || true)"
if [ -n "$leftovers" ]; then
  echo "Still found personal details in:" >&2
  echo "$leftovers" >&2
  exit 1
fi
echo "Check passed. Review a few files by eye, then commit agent-logs/."
