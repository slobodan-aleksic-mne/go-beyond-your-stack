# backend/ — Rust rules

Judges score how idiomatic this Rust is. Write it the way an experienced Rust engineer would.
Code shapes for every layer: the `rust-axum-patterns` skill.

## Structure

```
src/
  main.rs            start server, graceful shutdown
  lib.rs             module declarations + app(state) -> Router
  config.rs          typed Config::from_env() (Secret hides values from Debug); fails fast
    llm.rs           LlmProvider, LlmConfig (LLM_*)
  telemetry.rs       tracing subscriber setup
  clock.rs           SystemClock: the Clock adapter (tests use a FixedClock)
  state.rs           AppState (services only) + AppState::build(): the composition root
    repositories.rs  Repositories: one adapter per port, plus the StackCatalog
    build.rs with.rs llm.rs  the app on Postgres, the services over any ports, the LLM provider
  error.rs           ApiError: ServiceError → HTTP status + JSON body
  domain/            pure rules and types; unit tests at the bottom of each file
    entity types, <parent>_<entity> like every layer: ids skill user user_skill user_role
    user_project user_goal user_gap_item user_path skill_completion skill_checklist_item
    skill_content skill_explanation skill_quiz user_custom_skill_draft onboarding_check
    stack_suggestion session (the browser's key); project_skill (a project's suggestions: no route, stored as gap items);
    cross-entity rules keep rule names:
    graph paging validation words (whole-word matching) stack_tier demo (Ana, the one demo source), span (role and
    project years), experience (skill links, profile merge), skill_use (derived skill years),
    schedule (the study plan's finish date and missed days), learned (what the paths taught)
    study_time (`StudyTime`, whole minutes), percent (the one way to round a share)
    graph/           check.rs (GraphError, cycles) combine.rs (skills + kinds → Graph) kinds.rs
    stack_plan/      plan types (seed/stack_plans.json), language-only plans, graph-built
                     plans, role skills (role.rs), head start (fit.rs), order reasons (why.rs)
    stack_catalog/   built once at startup from seed/ (D16): stack + plan skills, chains,
                     every goal's plan, home and goal stack choices, distances
  views/             what the screens show, from the domain's facts: texts, labels, layout; pure,
                     unit tests at the bottom: path_badge path_progress_report skill_tree
                     user_gap_item user_gap_preview user_goal user_goal_preview user_path
  ports/             contracts the services need
    repositories/    one file per repository (see "Naming across layers") + RepoError
    llm.rs           trait LlmClient (JSON out), LlmError, LlmRequest, LlmTask
    clock.rs         trait Clock
  services/          use cases as structs, one per route file: <Name>Service (+ ServiceError
                     in services.rs); a replan is a UserPathService method
    prompts.rs       prompt text as pure functions (user text delimited and capped)
    experience.rs    what the role and project services share (link input, resolving links)
    project_skill.rs a project goal's suggestions, for the goal and user services
    learned.rs       finished skills, stacks and badges, for the Profile services
  repositories/
    postgres/        Pg<Name>Repository, one per port, sqlx only here (+ shared helpers
                     in postgres.rs: From<sqlx::Error>, paging, search; write.rs: begin_write, begin_timed)
    seed.rs          idempotent upsert from seed/: files.rs (read + cross-check) ordered.rs
                     (JSON objects in file order) stacks.rs (stack tiers, job titles) upsert.rs
  llm/
    resilient.rs     ResilientLlm<P: Provider>, the only LlmClient: cap, timeout, one retry
    json.rs          extract_json(): JSON out of fenced or chatty model replies
    openai.rs        OpenAiCompatibleProvider (base URL, model, key)
    fake.rs failing.rs  FakeProvider, FailingProvider (an outage)
  api/
    hardening.rs     harden(): body limit, timeout, panic → 500, JSON errors, headers, dev CORS
    testing.rs       #[cfg(test)] call()/request() helpers for router tests
    extract.rs       Json, Query, Path, Created
    extract/         user_param.rs (the guard of /v1/users/{user_id}/…), browser.rs (the cookie)
    paging.rs        PageQuery + Page<T>
    routes.rs        the whole API as one table: the open routes; routes/user.rs: one user's routes
                     (ROUTES.md order, full paths, Axum 0.8 {param} syntax)
    dto/error.rs     ErrorBody, ErrorCode (filled by src/error.rs)
    handlers/ dto/   the same 32 files (see "Naming across layers"); services/
                     and tests/api/ have them too. Every route and its file: ROUTES.md.
                     Every DTO and status code: DTOS.md.
tests/
  architecture.rs    layer rules; keep it passing
  startup.rs         the real binary: starts, stops on SIGTERM, refuses a bad config or database
  domain_rules.rs    cross-entity scenarios (goal change → gap → path → replan keeps progress)
  llm_fallback.rs    every AI spot with FailingProvider: labelled fallback, 503 on explanations
  api.rs             the one API test binary: `mod support;` + `mod api { … }`
  api/<file>.rs      one per handler file, same 32 names (user_goal.rs …); in-memory tests and
                     #[sqlx::test] tests against Postgres side by side
  support/mod.rs     test_state(), memory_app(), pg_app() (the only mod.rs)
  support/http.rs    get, post, patch, delete through the router without a network; send_as
  support/browser.rs test browsers: each user's requests carry their own cookie
  support/ana.rs     Ana's fixtures (the demo data, one source)
  support/in_memory.rs          Store: the tables every in-memory repository shares
  support/in_memory/<name>.rs   InMemory<Name>Repository, one per repository
```

Every folder has a sibling file with only `mod` / `pub use` lines (`domain.rs`, `ports.rs`,
`ports/repositories.rs`, `services.rs`, `repositories.rs`, `repositories/postgres.rs`, `llm.rs`,
`api.rs`, `api/handlers.rs`, `api/dto.rs`). Three of them also hold what their whole layer shares,
written once: `ports/repositories.rs` (`RepoError`), `services.rs` (`ServiceError`,
`ServiceResult`) and `repositories/postgres.rs` (`begin_write` and `begin_timed` from `write.rs`, `From<sqlx::Error> for RepoError`,
`limit_offset`, `total`, `contains_pattern`). No generic base repository, base service or extra
crate: each entity keeps its own short, explicit code.

## Naming across layers

One name per entity runs through every layer, so a file, a type or a table can be found from any
other. The name is `<parent>_<entity>`: the parent is the nearest entity id in the URL, **the user
included**; a resource with no id before it has a bare name. Every layer has the same 32 files
(ROUTES.md "File"), flat, never grouped by "public", "catalog" or "learning":

- no parent: `health skill home_stack goal_stack goal_role job_title stack_suggestion
  onboarding_option onboarding_check user session`
- `user_`: `setting skill skill_option custom_skill_draft role project goal
  goal_option goal_preview gap_item gap_preview path schedule_restart`
- `path_`: `badge progress_report`; `skill_`: `content explanation quiz checklist_item completion`;
  `quiz_`: `attempt`

| Layer | File | Name (`user_goal` as the example) |
|---|---|---|
| route | `api/routes.rs`, `api/routes/user.rs` | one `.route(…)` line per path |
| handler | `api/handlers/<name>.rs` | `<action>_<name>`: `list_user_goals`, `create_user_goal` |
| DTO | `api/dto/<name>.rs` | `UserGoal`, `UserGoalList`, `UserGoalCreate`… (DTOS.md) |
| service | `services/<name>.rs` | `UserGoalService::list`, `::create` |
| AppState | `state.rs` | field `user_goal: Arc<UserGoalService>` (the file name, singular) |
| domain | `domain/<name>.rs` | `UserGoal`, `GoalKind` |
| view | `views/<name>.rs` | `GoalFinished`, only when a screen needs built texts |
| repository | `ports/repositories/<name>.rs`, `repositories/postgres/<name>.rs` | `UserGoalRepository`, `PgUserGoalRepository` |
| table | `migrations/` | `user_goals`; a reference to it is `user_goal_id` |
| test | `tests/api/<name>.rs`, `tests/support/in_memory/<name>.rs` | `InMemoryUserGoalRepository` |

- **The names stay when the code shrinks:** a route's file exists in `handlers/`, `dto/`,
  `services/` and `tests/api/` under its one name; never delete, merge or rename it to save files
  (checked by `tests/architecture.rs`).
- **Handlers:** `<action>_<name>` with `list_`, `get_`, `create_`, `update_`, `delete_` (plus
  `search_skills`); a list is plural (`list_skill_quizzes`). A PATCH or PUT is always `update_`
  (never `approve_`); a POST to a collection is always `create_` (never a verb like `complete_`).
- **Services:** the handler's action without the name: `update_user_gap_item` →
  `UserGapItemService::update`. A replan is `UserPathService::replan`; `UserGapItemService`
  holds an `Arc<UserPathService>`.
- **Domain:** entity types use the same names; rules that span entities keep rule names
  (`graph`, `stack_plan`, `paging`, `validation`).
- **Repositories and tables** exist only for stored entities, with the same name. Computed
  resources (`user_goal_preview`, `path_progress_report`, `onboarding_check`…) have a service but
  no repository. Two exceptions: `UserSettingRepository` (the typed settings
  columns of `users`) and `SkillCompletionRepository` (exercise ticks too). `stack_tiers` and
  `stack_distances` are written by the seeder; the app reads them from the `StackCatalog`. Child tables take the entity's
  name as prefix (`user_paths` → `user_path_steps`; `user_roles` →
  `user_role_skills`) and belong to its repository.

| Repository | Tables |
|---|---|
| `UserRepository`, `UserSettingRepository` | users |
| `SessionRepository` | sessions |
| `SkillRepository` | skills, skill_relations |
| `JobTitleRepository` | job_titles |
| `UserSkillRepository` | user_skills |
| `UserRoleRepository` | user_roles, user_role_skills |
| `UserProjectRepository` | user_projects, user_project_skills |
| `UserGoalRepository` | user_goals |
| `UserGapItemRepository` | user_gap_items |
| `UserCustomSkillDraftRepository` | user_custom_skill_drafts |
| `UserPathRepository` | user_paths, user_path_steps |
| `SkillCompletionRepository` | skill_completions, skill_checklist_items |
| `SkillContentRepository` | skill_contents |
| `SkillExplanationRepository` | skill_explanations |
| `SkillQuizRepository` | skill_quizzes |

Other ports: `LlmClient`, `Clock`. Fallbacks are domain functions over the seed's data, not a port.

## Layer rules (enforced by tests/architecture.rs)

- `domain/`: no axum, sqlx, reqwest, tokio, and no other crate modules.
- `views/`: depend on `domain/` only. A new screen text goes here, a new rule in `domain/`. Two kinds
  of text stay in `domain/`: validation messages, and a path version's diff lines (stored with it).
- `ports/`: traits and error types only; no adapters.
- `services/`: depend on `domain/`, `views/` and `ports/`. Never import sqlx, reqwest, `repositories/`, `llm/`,
  `api/` or `state`.
- `repositories/` and `llm/`: implement ports; the only places sqlx and reqwest appear.
- `api/`: handlers call services from `AppState`; never repositories, llm or ports.
- `state.rs`: the only module that knows every concrete type.

## Comments

- Every file starts with `//!`: what the module is for. `missing_docs` is on (`Cargo.toml`), so
  every public item needs `///`; private functions, types and constants get one too.
- A doc comment says what the item is and what a caller can rely on (limits, errors, order), not
  how it works line by line. Trait impl methods (`from`, `fmt`, `into_response`) inherit the
  trait's docs and get none.
- Inline `//` only for a *why* the code cannot say (lock order, a reversed graph link, why a
  rejection is 400). Never restate the code; a comment that would go stale is deleted.

## Tests and coverage

- 100 % line and function coverage (`cargo llvm-cov`, see AGENTS.md "Commands"), with every edge
  case a rule names: empty input, limits ±1, unknown ids, conflicts, repeated calls, AI off.
- Unit tests sit at the bottom of their file; `#[sqlx::test]` tests use a fresh database per
  test (from `DATABASE_URL` in `.cargo/config.toml`, the docker-compose dev database).
- Code that only a failing database could reach (a `?` mid-transaction) may stay uncovered as a
  region, never as a line: write it so the line also runs on the success path.
- Log calls stay on one line (`tracing::info!(?report, "seeded")`): their field lines only run
  when a subscriber listens, so a split call leaves lines uncovered.
- An async block a test never polls counts as uncovered: pass `std::future::ready(())`.
- A DTO branch only a lib unit test reaches still counts as missed (the API test binary
  compiles it uncovered and the merge keeps the miss): test DTO conversions from `tests/api/`.

## Rust rules

- Avoid `unwrap()` / `expect()` in application code (`unwrap_used` is denied in `Cargo.toml`).
  Use `?` and typed errors. `clippy.toml` allows them in tests; startup code may
  `expect("why this cannot fail")`.
- Error chain: `RepoError`, `LlmError` (ports) → `ServiceError` (services) → `ApiError` (error.rs)
  with `From` impls. `Conflict` → 409, `Invalid` → 422, `NotFound` → 404, the rest → 500. Server errors log via `tracing::error!` and return a generic message.
- Newtypes for IDs (`SkillId(Uuid)`, `UserId(Uuid)`) and enums for closed sets. Domain types derive
  only serde: repositories bind `id.0` and parse enums from text; DTOs expose plain `Uuid`.
- Port traits used as `Arc<dyn …>` need `#[async_trait]` and `Send + Sync + Debug` bounds.
- Services are structs with `new(…)` taking their ports; methods take `&self`.
- Prefer owned data and `Clone` in the domain over lifetime gymnastics.
- A path's steps are a `Trail` (`domain/stack_plan/trail.rs`): use `finished()`, `ahead()` and
  `current()`; never pass a step list with a `done` count or cut it by hand.
- Study time is `StudyTime`, never a float; only DTOs turn it into hours (`f64`).
- A choice a caller makes is an enum (`Save::New`, `GapMove::Add`, `PlanStart::Today`), not a `bool`.
- One shared `reqwest::Client`; timeouts with `tokio::time::timeout` inside `llm/`.
- `tracing` with structured fields; never log secrets or full prompts.
- Every public domain function has unit tests, including edge cases (cycles, empty gap,
  already-met skills, higher target on a done skill).
- **Checked SQL:** queries are `sqlx::query!`, `query_as!` (a row struct with named fields, never a
  tuple) or `query_scalar!`; only `SET LOCAL` and the advisory lock are plain. Builds read the saved
  schema in `.sqlx/` (`SQLX_OFFLINE` in `.cargo/config.toml`), so they need no database. After
  changing a query or a migration, run `scripts/sqlx-prepare.sh` and commit `.sqlx/`.
- After changing a DTO: `cargo test` so ts-rs regenerates `frontend/src/api/generated/`.
- Clippy pedantic is on as warnings: fix them or allow one locally with a reason; don't fight style
  lints for long.

## Security and transactions

- Validate every request in the service: lengths, ranges (level 1–5), enums. Return
  `ServiceError::Invalid` (422). Never trust IDs from the client to exist: check and return 404.
- SQL only with bound parameters; never `format!` a query.
- `api::harden()` adds body limit, timeout, security headers and dev-only CORS to the router.
- Write transactions: lock the user's row first (`SELECT … FOR UPDATE`), then other tables, always
  in that order. No LLM or HTTP calls inside a transaction.
- `UserGapItemRepository::save(…, expected)` and `UserPathRepository::create` return
  `RepoError::Conflict` when the latest version changed; it surfaces as `409 Conflict`.
- Idempotent writes use `ON CONFLICT`. Constraints in migrations back every invariant (unique,
  partial unique, `CHECK`, foreign keys).
- Seeding takes `pg_advisory_xact_lock(hashtext('seed-skills'))`.
- LLM prompts put user text in a delimited block, capped in length; responses are validated and
  never executed.

## Modules and models

- Files stay at 100–150 lines (inline tests excluded). Split by responsibility or entity.
- An entity's variants live together; share fields by composition, not inheritance:

```rust
#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkillCreate {
    pub name: String,
    pub parent_id: Option<SkillId>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Skill {
    pub id: SkillId,
    pub source: SkillSource,
    #[serde(flatten)]
    #[ts(flatten)]
    pub fields: SkillCreate,
}

/// Partial update: all fields optional, so it is its own struct.
#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkillUpdate {
    pub name: Option<String>,
    pub parent_id: Option<Option<SkillId>>,
}
```

## Never

- Edit `seed/skills.json`.
- Put business rules in handlers, repositories or the frontend.
- Import sqlx, reqwest, `repositories/` or `llm/` in `services/` or `domain/`.
- Add a dependency without a reason you could write in the decision log.
- Add auth, caching, metrics, CI/CD or more crates.
