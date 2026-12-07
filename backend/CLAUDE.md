# backend/ — Rust rules

Judges score how idiomatic this Rust is. Write it the way an experienced Rust engineer would.
Code shapes for every layer: the `rust-axum-patterns` skill.

## Structure

```
src/
  main.rs            start server, graceful shutdown
  lib.rs             module declarations + app(state) -> Router
  config.rs          typed Config::from_env(); fails fast with a clear message
  telemetry.rs       tracing subscriber setup
  state.rs           AppState (services only) + AppState::build(): the composition root
  error.rs           ApiError: ServiceError → HTTP status + JSON body
  domain/            pure rules and types; unit tests at the bottom of each file
    ids.rs skill.rs graph.rs goal.rs gap.rs path.rs progress.rs replan.rs content.rs
  ports/             contracts the services need
    repositories/    skill.rs user.rs goal.rs path.rs progress.rs step_content.rs (+ RepoError)
    llm.rs           trait LlmClient, LlmError, LlmRequest/LlmResponse
    clock.rs         trait Clock
    fallback_catalog.rs  trait FallbackCatalog (fixed fallback data only)
  services/          use cases as structs: ProfileService GoalService GapService PathService
                     ReplanService ProgressService ContentService (+ ServiceError in services.rs)
    prompts.rs       prompt text as pure functions (user text delimited and capped)
  repositories/
    postgres/        PgSkillRepository … one per port, sqlx only here
    seed.rs          idempotent graph upsert from seed/
  llm/
    resilient.rs     ResilientLlm<C>: concurrency cap, timeout, retry around any LlmClient
    json.rs          extract_json(): JSON out of fenced or chatty model replies
    openai.rs        OpenAI-compatible client (base URL, model, key)
    fake.rs failing.rs
    fallback.rs      FileFallbackCatalog: implements FallbackCatalog from seed/stacks.json + templates
  api/
    hardening.rs     harden(): body limit, timeout, security headers, dev-only CORS
    extract.rs       UserPath (later AuthUser): the one guard for /v1/users/{user_id}/…
    paging.rs        PageQuery + Page<T>
    routes.rs        merges the resource routers; Axum 0.8 {param} syntax
    routes/ handlers/ dto/   the same 22 files, one per entity (see "Route files"):
                     health user session setting onboarding cv skill custom_skill content
                     explanation quiz checklist_item completion home_stack stack_suggestion
                     job_title role project goal gap path schedule
                     Every route: ROUTES.md. Every DTO and status code: DTOS.md.
tests/
  support/mod.rs     in-memory ports, Ana fixtures, test app builder (the only mod.rs)
  architecture.rs    layer rules; keep it passing
  domain_rules.rs    cross-module scenarios (goal change → gap → path → replan keeps progress)
  *_api.rs           end-to-end API tests against Postgres (#[sqlx::test])
```

Every folder has a sibling file with only `mod` / `pub use` lines (`domain.rs`, `ports.rs`,
`ports/repositories.rs`, `services.rs`, `repositories.rs`, `repositories/postgres.rs`, `llm.rs`,
`api.rs`, `api/handlers.rs`, `api/dto.rs`).

## Route files

`api/routes/`, `api/handlers/` and `api/dto/` have one file per root entity, named in the
singular: every path family that starts with that entity lives there (`goal.rs` holds
`/v1/goal-stacks`, `/v1/goal-roles`, `…/goals`, `…/goal-options`, `…/goal-previews`). Never group
routes by "public", "catalog" or "learning" (the user rejected them): a group name must be an
entity in the path. A resource nested under another entity's id gets its own file named after its
own segment (`…/skills/{skill_id}/contents` → `content.rs`, `…/checklist-items` → `checklist_item.rs`).

## Layer rules (enforced by tests/architecture.rs)

- `domain/`: no axum, sqlx, reqwest, tokio, and no other crate modules.
- `ports/`: traits and error types only; no adapters.
- `services/`: depend on `domain/` and `ports/`. Never import sqlx, reqwest, `repositories/`, `llm/`,
  `api/` or `state`.
- `repositories/` and `llm/`: implement ports; the only places sqlx and reqwest appear.
- `api/`: handlers call services from `AppState`; never repositories, llm or ports.
- `state.rs`: the only module that knows every concrete type.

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
- One shared `reqwest::Client`; timeouts with `tokio::time::timeout` inside `llm/`.
- `tracing` with structured fields; never log secrets or full prompts.
- Every public domain function has unit tests, including edge cases (cycles, empty gap,
  already-met skills, higher target on a done skill).
- After changing a query: `cargo sqlx prepare`, commit `.sqlx/`.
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
- `PathRepository::save_version(plan, expected_version)` returns `RepoError::Conflict` when the
  latest version changed; it surfaces as `409 Conflict`.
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
