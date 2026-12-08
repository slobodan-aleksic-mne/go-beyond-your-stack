#!/usr/bin/env bash
# For the demo: moves Ana's plan, path and finished steps five days back, so the bell in the header
# says she missed a study day. Run it after "Skip to demo profile" (which resets her), then reload.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

ana="(SELECT id FROM users WHERE id = '01930000-0000-7000-8000-000000000a0a')"
docker compose exec -T db psql -U app -d app -q -v ON_ERROR_STOP=1 <<SQL
BEGIN;
UPDATE users SET plan_started_on = current_date - 5 WHERE id = $ana;
UPDATE user_paths SET created_at = created_at - interval '6 days' WHERE user_id = $ana;
UPDATE skill_completions SET done_at = done_at - interval '6 days' WHERE user_id = $ana;
COMMIT;
SQL
echo "Done. Reload the page and open the bell."
