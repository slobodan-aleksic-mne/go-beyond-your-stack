#!/usr/bin/env bash
# PostToolUse: catch the frontend mistakes that matter most for this challenge.
# Exit 2 sends the message back to Claude so it fixes the file; the edit itself is kept.
set -uo pipefail

command -v jq >/dev/null || exit 0   # protect-files.sh reports a missing jq
input="$(cat)"
path="$(jq -r '.tool_input.file_path // ""' <<<"$input")"
src="$CLAUDE_PROJECT_DIR/frontend/src"

case "$path" in
  "$src"/*.ts | "$src"/*.tsx) ;;
  *) exit 0 ;;
esac
[ -f "$path" ] || exit 0
rel="${path#"$src"/}"

# 1. Only a feature's own api.ts may import that feature's mocks.
if grep -qE "from ['\"][^'\"]*mocks/" "$path"; then
  case "$rel" in
    features/*/api.ts | features/*/api/*.ts) ;;
    *)
      echo "frontend rule: $rel imports mock data. Only the owning feature's api.ts may read mocks/; use its query hooks instead." >&2
      exit 2 ;;
  esac
fi

# 2. A feature must not import another feature's internals.
if [[ "$rel" == features/* ]]; then
  own="$(cut -d/ -f2 <<<"$rel")"
  if grep -oE "from ['\"]@/features/[^/'\"]+" "$path" | grep -v "@/features/$own" >/dev/null; then
    echo "frontend rule: $rel imports another feature. Move the shared piece to components/, hooks/ or types/." >&2
    exit 2
  fi
fi

# 3a. Security: no raw HTML rendering, no secrets in the public bundle.
if grep -nE "dangerouslySetInnerHTML" "$path" >/dev/null; then
  echo "frontend rule: $rel uses dangerouslySetInnerHTML. Render API and AI text as plain text." >&2
  exit 2
fi
if grep -nE "VITE_[A-Z_]*(KEY|SECRET|TOKEN|PASSWORD)" "$path" >/dev/null; then
  echo "frontend rule: $rel reads a secret-looking VITE_ variable. VITE_ variables are public; secrets stay in the backend." >&2
  exit 2
fi

# 3. Business-logic smell in pages and components: sorting, effort maths, prerequisite filtering.
case "$rel" in
  pages/* | layouts/* | components/* | features/*/components/*)
    if grep -nE "\.sort\(|effort.*[*/]|topolog|prerequisite.*filter" "$path" >/dev/null; then
      echo "frontend rule: $rel looks like it computes domain data (sorting, effort maths or prerequisite filtering). The API must return this ready to display; put it in the mock JSON for now. If this is pure presentation, ignore this message." >&2
      exit 2
    fi ;;
esac

# 4. Pages compose features only: no data hooks or fetch calls of their own.
case "$rel" in
  pages/*)
    if grep -nE "useQuery\(|useMutation\(|fetch\(" "$path" >/dev/null; then
      echo "frontend rule: $rel fetches data. Pages only compose feature components; put queries in the feature's api.ts." >&2
      exit 2
    fi ;;
esac

exit 0
