#!/usr/bin/env bash
# UserPromptSubmit: when the user's message looks like a correction or a repeated instruction,
# add a reminder to the context so Claude turns it into a permanent rule (never-say-it-twice skill).
# Never blocks the prompt. Text printed to stdout is added to Claude's context.
set -uo pipefail

command -v jq >/dev/null || exit 0   # protect-files.sh reports a missing jq
input="$(cat)"
prompt="$(jq -r '.prompt // ""' <<<"$input" | tr '[:upper:]' '[:lower:]')"
[ -z "$prompt" ] && exit 0

patterns=(
  "(same|this|that) (mistake|thing|error|problem) again" "again[?!]" "not again" "i already (said|told|asked)" "i told you" "as i said" "how many times"
  "we (already )?(decided|agreed)" "you (keep|always|forgot|ignored|didn.t)" "still (wrong|not|doing)"
  "^(no|nope|wrong|stop)[,. !]" "don.t (do|use|add|put|change)" "never (do|use|add|put)"
  "that.s (not what|wrong)" "not what i (asked|wanted|said)" "(^|[^a-z])undo([^a-z]|$)" "revert that" "roll (it )?back"
  "i said" "remember (to|that)" "from now on" "always (use|do|put)"
)

for pattern in "${patterns[@]}"; do
  if grep -qE "$pattern" <<<"$prompt"; then
    cat <<'EOF'
[never-say-it-twice] This message looks like a correction or a repeated instruction.
After handling it, follow the never-say-it-twice skill: write the lesson as a rule in the most
specific file that owns it (skill, folder CLAUDE.md, or AGENTS.md "Learned rules"), extend a
hook/test/reviewer check if one could catch it, commit it as "Learn: …", and say in one line
where the rule now lives. If this is not actually a correction, ignore this note.
EOF
    exit 0
  fi
done

exit 0
