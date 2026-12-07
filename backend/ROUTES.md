# API routes (the contract)

The REST contract the Rust API serves and the frontend calls. Rules: AGENTS.md ("REST paths follow
one pattern") and backend/CLAUDE.md ("Naming across layers"). Change a route here first, then in Rust, the
frontend `api.ts` and the tests. "File" names the file in every layer
(`api/routes/`, `api/handlers/`, `api/dto/`, `services/`, `tests/api/`): `<parent>_<entity>`, the
parent being the nearest id in the path, the user included (backend/CLAUDE.md "Naming across
layers").

`/api` is mounted once; the version is written in every route's own path. `{user_id}` routes take
the `UserParam` extractor (later `AuthUser`). Paged lists take `q`, `cursor`, `limit` (1–50) and
return `{ items, nextCursor, total }`.

| # | Method | Path | File | Handler |
|---|---|---|---|---|
| 1 | GET | `/api/health` | health | `get_health` |
| 2 | GET | `/api/v1/skills?q=&cursor=&limit=` | skill | `search_skills` |
| 3 | GET | `/api/v1/home-stacks?q=&cursor=&limit=` | home_stack | `list_home_stacks` |
| 4 | GET | `/api/v1/home-stacks/{stack_id}` | home_stack | `get_home_stack` |
| 5 | GET | `/api/v1/goal-stacks?q=&cursor=&limit=` | goal_stack | `list_goal_stacks` |
| 6 | GET | `/api/v1/goal-roles?q=&cursor=&limit=` | goal_role | `list_goal_roles` |
| 7 | GET | `/api/v1/job-titles?q=&cursor=&limit=` | job_title | `list_job_titles` |
| 8 | POST | `/api/v1/stack-suggestions` | stack_suggestion | `create_stack_suggestion` |
| 9 | GET | `/api/v1/onboarding-options` | onboarding_option | `list_onboarding_options` |
| 10 | POST | `/api/v1/onboarding-checks` | onboarding_check | `create_onboarding_check` |
| 11 | POST | `/api/v1/cv-analyses` | cv_analysis | `create_cv_analysis` |
| 12 | POST | `/api/v1/cv-applications` | cv_application | `create_cv_application` |
| 13 | POST | `/api/v1/users` | user | `create_user` |
| 14 | GET | `/api/v1/users/{user_id}` | user | `get_user` |
| 15 | PATCH | `/api/v1/users/{user_id}` | user | `update_user` |
| 16 | POST | `/api/v1/sessions` | session | `create_session` |
| 17 | GET | `/api/v1/sessions/{session_id}` | session | `get_session` |
| 18 | DELETE | `/api/v1/sessions/{session_id}` | session | `delete_session` |
| 19 | GET | `/api/v1/users/{user_id}/settings` | user_setting | `list_user_settings` |
| 20 | PATCH | `/api/v1/users/{user_id}/settings/{setting_id}` | user_setting | `update_user_setting` |
| 21 | GET | `/api/v1/users/{user_id}/skills?sort=` | user_skill | `list_user_skills` |
| 22 | POST | `/api/v1/users/{user_id}/skills` | user_skill | `create_user_skill` |
| 23 | PATCH | `/api/v1/users/{user_id}/skills/{skill_id}` | user_skill | `update_user_skill` |
| 24 | DELETE | `/api/v1/users/{user_id}/skills/{skill_id}` | user_skill | `delete_user_skill` |
| 25 | GET | `/api/v1/users/{user_id}/skill-options?q=&cursor=&limit=` | user_skill_option | `list_user_skill_options` |
| 26 | POST | `/api/v1/users/{user_id}/custom-skill-drafts` | user_custom_skill_draft | `create_user_custom_skill_draft` |
| 27 | GET | `/api/v1/users/{user_id}/roles` | user_role | `list_user_roles` |
| 28 | POST | `/api/v1/users/{user_id}/roles` | user_role | `create_user_role` |
| 29 | PUT | `/api/v1/users/{user_id}/roles/{role_id}` | user_role | `update_user_role` |
| 30 | DELETE | `/api/v1/users/{user_id}/roles/{role_id}` | user_role | `delete_user_role` |
| 31 | GET | `/api/v1/users/{user_id}/projects` | user_project | `list_user_projects` |
| 32 | POST | `/api/v1/users/{user_id}/projects` | user_project | `create_user_project` |
| 33 | PUT | `/api/v1/users/{user_id}/projects/{project_id}` | user_project | `update_user_project` |
| 34 | DELETE | `/api/v1/users/{user_id}/projects/{project_id}` | user_project | `delete_user_project` |
| 35 | POST | `/api/v1/users/{user_id}/cv-imports` | user_cv_import | `create_user_cv_import` |
| 36 | GET | `/api/v1/users/{user_id}/goals` | user_goal | `list_user_goals` |
| 37 | POST | `/api/v1/users/{user_id}/goals` | user_goal | `create_user_goal` |
| 38 | GET | `/api/v1/users/{user_id}/goal-options` | user_goal_option | `list_user_goal_options` |
| 39 | POST | `/api/v1/users/{user_id}/goal-previews` | user_goal_preview | `create_user_goal_preview` |
| 40 | GET | `/api/v1/users/{user_id}/gap-items` | user_gap_item | `list_user_gap_items` |
| 41 | POST | `/api/v1/users/{user_id}/gap-items` | user_gap_item | `create_user_gap_item` |
| 42 | PATCH | `/api/v1/users/{user_id}/gap-items/{item_id}` | user_gap_item | `update_user_gap_item` |
| 43 | DELETE | `/api/v1/users/{user_id}/gap-items/{item_id}` | user_gap_item | `delete_user_gap_item` |
| 44 | POST | `/api/v1/users/{user_id}/gap-previews` | user_gap_preview | `create_user_gap_preview` |
| 45 | GET | `/api/v1/users/{user_id}/paths` | user_path | `list_user_paths` |
| 46 | POST | `/api/v1/users/{user_id}/paths` | user_path | `create_user_path` |
| 47 | GET | `/api/v1/users/{user_id}/paths/{path_id}` | user_path | `get_user_path` |
| 48 | PATCH | `/api/v1/users/{user_id}/paths/{path_id}` | user_path | `update_user_path` |
| 49 | GET | `/api/v1/users/{user_id}/paths/{path_id}/badges` | path_badge | `list_path_badges` |
| 50 | GET | `/api/v1/users/{user_id}/paths/{path_id}/progress-reports` | path_progress_report | `list_path_progress_reports` |
| 51 | GET | `/api/v1/users/{user_id}/skills/{skill_id}/contents` | skill_content | `list_skill_contents` |
| 52 | POST | `/api/v1/users/{user_id}/skills/{skill_id}/explanations` | skill_explanation | `create_skill_explanation` |
| 53 | GET | `/api/v1/users/{user_id}/skills/{skill_id}/quizzes` | skill_quiz | `list_skill_quizzes` |
| 54 | GET | `/api/v1/users/{user_id}/skills/{skill_id}/quizzes/{quiz_id}?attempt=` | skill_quiz | `get_skill_quiz` |
| 55 | POST | `/api/v1/users/{user_id}/skills/{skill_id}/quizzes/{quiz_id}/attempts` | quiz_attempt | `create_quiz_attempt` |
| 56 | GET | `/api/v1/users/{user_id}/skills/{skill_id}/checklist-items` | skill_checklist_item | `list_skill_checklist_items` |
| 57 | PUT | `/api/v1/users/{user_id}/skills/{skill_id}/checklist-items/{item_id}` | skill_checklist_item | `update_skill_checklist_item` |
| 58 | POST | `/api/v1/users/{user_id}/skills/{skill_id}/completions` | skill_completion | `create_skill_completion` |
| 59 | POST | `/api/v1/users/{user_id}/schedule-restarts` | user_schedule_restart | `create_user_schedule_restart` |

Notes the frontend already follows:
- **Sessions (16–18):** until auth is decided the one session's id is `current`
  (`GET`/`DELETE /api/v1/sessions/current`); `POST /api/v1/sessions` takes `{ userId }` or
  `{ demo: true }` ("Skip to demo profile" signs in as the seeded demo user).
- **Skill search (2)** also takes `exclude=<id,id>` (skills the caller already picked).
- **Skill options (25)** take `for`: none for Profile (skills the user lacks), `gap` for "Add skill
  to gap", `role:<id>` or `project:<id>` when learning for one.
- **Path ids:** the frontend reads the active path's id from `GET …/goals` (`items[0].pathId`).
- **Gap items (42):** `{ status }` is `approved`, `rejected` or `suggested` (undo); "Approve all"
  sends one PATCH per suggestion. Only a project goal has suggestions (`review` in 40).
- **`/api/demo/switches`** is a dev-only mock helper (`?llm=`, `?conflict=`, `?fail=`, `?missed=`),
  not part of the contract.

Request and response types: `DTOS.md`. Settings (19–20) hold `ai-assistance` (the AI on/off switch), `study-hours` and `study-days`.
Status codes and error bodies: `DTOS.md` ("HTTP status codes").
