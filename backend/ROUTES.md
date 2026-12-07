# API routes (the contract)

The REST contract the Rust API serves and the frontend calls. Rules: AGENTS.md ("REST paths follow
one pattern") and backend/CLAUDE.md ("Route files"). Change a route here first, then in Rust, the
frontend `api.ts` and the tests.

`/api` is mounted once; the version is written in every route's own path. `{user_id}` routes take
the `UserPath` extractor (later `AuthUser`). Paged lists take `q`, `cursor`, `limit` (1–50) and
return `{ items, nextCursor, total }`.

| # | Method | Path | File | Handler |
|---|---|---|---|---|
| 1 | GET | `/api/health` | health | `get_health` |
| 2 | GET | `/api/v1/skills?q=&cursor=&limit=` | skill | `search_skills` |
| 3 | GET | `/api/v1/home-stacks?q=&cursor=&limit=` | home_stack | `list_home_stacks` |
| 4 | GET | `/api/v1/home-stacks/{stack_id}` | home_stack | `get_home_stack` |
| 5 | GET | `/api/v1/goal-stacks?q=&cursor=&limit=` | goal | `list_goal_stacks` |
| 6 | GET | `/api/v1/goal-roles?q=&cursor=&limit=` | goal | `list_goal_roles` |
| 7 | GET | `/api/v1/job-titles?q=&cursor=&limit=` | job_title | `list_job_titles` |
| 8 | POST | `/api/v1/stack-suggestions` | stack_suggestion | `create_stack_suggestion` |
| 9 | GET | `/api/v1/onboarding-options` | onboarding | `list_onboarding_options` |
| 10 | POST | `/api/v1/onboarding-checks` | onboarding | `create_onboarding_check` |
| 11 | POST | `/api/v1/cv-analyses` | cv | `create_cv_analysis` |
| 12 | POST | `/api/v1/cv-applications` | cv | `create_cv_application` |
| 13 | POST | `/api/v1/users` | user | `create_user` |
| 14 | GET | `/api/v1/users/{user_id}` | user | `get_user` |
| 15 | PATCH | `/api/v1/users/{user_id}` | user | `update_user` |
| 16 | POST | `/api/v1/sessions` | session | `create_session` |
| 17 | GET | `/api/v1/sessions/{session_id}` | session | `get_session` |
| 18 | DELETE | `/api/v1/sessions/{session_id}` | session | `delete_session` |
| 19 | GET | `/api/v1/users/{user_id}/settings` | setting | `list_settings` |
| 20 | PATCH | `/api/v1/users/{user_id}/settings/{setting_id}` | setting | `update_setting` |
| 21 | GET | `/api/v1/users/{user_id}/skills?sort=` | skill | `list_user_skills` |
| 22 | POST | `/api/v1/users/{user_id}/skills` | skill | `create_user_skill` |
| 23 | PATCH | `/api/v1/users/{user_id}/skills/{skill_id}` | skill | `update_user_skill` |
| 24 | DELETE | `/api/v1/users/{user_id}/skills/{skill_id}` | skill | `delete_user_skill` |
| 25 | GET | `/api/v1/users/{user_id}/skill-options?q=&cursor=&limit=` | skill | `list_skill_options` |
| 26 | POST | `/api/v1/users/{user_id}/custom-skill-drafts` | custom_skill | `create_custom_skill_draft` |
| 27 | GET | `/api/v1/users/{user_id}/roles` | role | `list_roles` |
| 28 | POST | `/api/v1/users/{user_id}/roles` | role | `create_role` |
| 29 | PUT | `/api/v1/users/{user_id}/roles/{role_id}` | role | `update_role` |
| 30 | DELETE | `/api/v1/users/{user_id}/roles/{role_id}` | role | `delete_role` |
| 31 | GET | `/api/v1/users/{user_id}/projects` | project | `list_projects` |
| 32 | POST | `/api/v1/users/{user_id}/projects` | project | `create_project` |
| 33 | PUT | `/api/v1/users/{user_id}/projects/{project_id}` | project | `update_project` |
| 34 | DELETE | `/api/v1/users/{user_id}/projects/{project_id}` | project | `delete_project` |
| 35 | POST | `/api/v1/users/{user_id}/cv-imports` | cv | `create_cv_import` |
| 36 | GET | `/api/v1/users/{user_id}/goals` | goal | `list_goals` |
| 37 | POST | `/api/v1/users/{user_id}/goals` | goal | `create_goal` |
| 38 | GET | `/api/v1/users/{user_id}/goal-options` | goal | `list_goal_options` |
| 39 | POST | `/api/v1/users/{user_id}/goal-previews` | goal | `create_goal_preview` |
| 40 | GET | `/api/v1/users/{user_id}/gap-items` | gap | `list_gap_items` |
| 41 | POST | `/api/v1/users/{user_id}/gap-items` | gap | `create_gap_item` |
| 42 | PATCH | `/api/v1/users/{user_id}/gap-items/{item_id}` | gap | `update_gap_item` |
| 43 | DELETE | `/api/v1/users/{user_id}/gap-items/{item_id}` | gap | `delete_gap_item` |
| 44 | POST | `/api/v1/users/{user_id}/gap-previews` | gap | `create_gap_preview` |
| 45 | GET | `/api/v1/users/{user_id}/paths` | path | `list_paths` |
| 46 | POST | `/api/v1/users/{user_id}/paths` | path | `create_path` |
| 47 | GET | `/api/v1/users/{user_id}/paths/{path_id}` | path | `get_path` |
| 48 | PATCH | `/api/v1/users/{user_id}/paths/{path_id}` | path | `update_path` |
| 49 | GET | `/api/v1/users/{user_id}/paths/{path_id}/badges` | path | `list_path_badges` |
| 50 | GET | `/api/v1/users/{user_id}/paths/{path_id}/progress-reports` | path | `list_path_progress_reports` |
| 51 | GET | `/api/v1/users/{user_id}/skills/{skill_id}/contents` | content | `list_skill_contents` |
| 52 | POST | `/api/v1/users/{user_id}/skills/{skill_id}/explanations` | explanation | `create_skill_explanation` |
| 53 | GET | `/api/v1/users/{user_id}/skills/{skill_id}/quizzes` | quiz | `list_skill_quizzes` |
| 54 | GET | `/api/v1/users/{user_id}/skills/{skill_id}/quizzes/{quiz_id}?attempt=` | quiz | `get_skill_quiz` |
| 55 | POST | `/api/v1/users/{user_id}/skills/{skill_id}/quizzes/{quiz_id}/attempts` | quiz | `create_quiz_attempt` |
| 56 | GET | `/api/v1/users/{user_id}/skills/{skill_id}/checklist-items` | checklist_item | `list_skill_checklist_items` |
| 57 | PUT | `/api/v1/users/{user_id}/skills/{skill_id}/checklist-items/{item_id}` | checklist_item | `update_skill_checklist_item` |
| 58 | POST | `/api/v1/users/{user_id}/skills/{skill_id}/completions` | completion | `create_skill_completion` |
| 59 | POST | `/api/v1/users/{user_id}/schedule-restarts` | schedule | `create_schedule_restart` |

Notes the frontend already follows:
- **Sessions (16–18):** until auth is decided the one session's id is `current`
  (`GET`/`DELETE /api/v1/sessions/current`); `POST /api/v1/sessions` takes `{ userId }` or
  `{ demo: true }` ("Skip to demo profile" signs in as the seeded demo user).
- **Skill search (2)** also takes `exclude=<id,id>` (skills the caller already picked).
- **Skill options (25)** take `for`: none for Profile (skills the user lacks), `gap` for "Add skill
  to gap", `role:<id>` or `project:<id>` when learning for one.
- **Path ids:** the frontend reads the active path's id from `GET …/goals` (`items[0].pathId`).
- **Gap items (42):** `{ status }` is `approved`, `rejected` or `suggested` (undo); "Approve all"
  sends one PATCH per suggestion.
- **`/api/demo/switches`** is a dev-only mock helper (`?llm=`, `?conflict=`, `?fail=`, `?missed=`),
  not part of the contract.

Request and response types: `DTOS.md`. Settings (19–20) hold `ai-assistance` (the AI on/off switch), `study-hours` and `study-days`.
Status codes and error bodies: `DTOS.md` ("HTTP status codes").
