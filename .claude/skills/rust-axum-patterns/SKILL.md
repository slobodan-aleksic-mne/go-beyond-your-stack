---
name: rust-axum-patterns
description: Reference code for the Rust backend in backend/ — hexagonal layout in one crate (domain, ports, services as structs, repositories/postgres, llm adapters, api), Axum 0.8, sqlx 0.9 transactions with row locks and optimistic checks, the error chain, security hardening, ResilientLlm, UUID v5/v7, ts-rs DTOs, graceful shutdown and tests with in-memory ports. Use whenever writing or changing Rust code in backend/.
---

# Rust + Axum patterns

**The real code is the reference.** This skill says which file to copy for each pattern. Rules live
in `AGENTS.md` and `backend/CLAUDE.md`; if something here seems to disagree with them, the rules win.

## Where each pattern lives (`backend/`)

| Pattern | Copy from |
|---|---|
| Newtype ids, v5 for graph skills, v7 for the rest | `src/domain/ids.rs` |
| An enum with a stored text form | `src/domain/user_goal.rs` (`GoalKind`) |
| Input limits with one message per field | `src/domain/validation.rs` (`FieldErrors`) |
| A port and `RepoError` | `src/ports/repositories.rs`, `src/ports/repositories/user_path.rs` |
| A service over its ports | `src/services/stack_suggestion.rs` |
| A replan (expected version, then save) | `src/services/user_path.rs` (`replan`) |
| A repository | `src/repositories/postgres/user_goal.rs` |
| Opening a write: timeouts, then the user's row lock | `src/repositories/postgres/write.rs` (`begin_write`) |
| A locked write with a version check | `src/repositories/postgres/user_gap_item.rs` (`save`) |
| An idempotent upsert | `src/repositories/postgres/skill_completion.rs` |
| Seeding under an advisory lock | `src/repositories/seed/upsert.rs` |
| Errors to HTTP | `src/services.rs` → `src/error.rs` → `src/api/dto/error.rs` |
| Extractors whose rejections are JSON errors | `src/api/extract.rs` |
| Paged lists | `src/api/paging.rs` |
| Every route | `src/api/routes.rs`, `src/api/routes/user.rs` |
| Handler, DTO | `user_gap_item.rs` in `src/api/handlers/`, `dto/` |
| Body limit, timeout, headers, dev CORS | `src/api/hardening.rs` (`harden()`) |
| Composition root | `src/state.rs`, `src/state/build.rs`, `src/state/with.rs` |
| Start and graceful shutdown | `src/main.rs`, `src/lib.rs` |

## An AI feature, end to end

1. A prompt as a pure function in `src/services/prompts/`: rules in `system`, user text only inside
   `<learner>` through `field()` (capped, no angle brackets), `DATA_RULE`, the exact JSON shape with
   its length limits, and `max_tokens` for the answer alone.
2. A variant of `LlmTask` (`src/ports/llm.rs`) and its reply in `src/llm/fake.rs`.
3. The reply's type with a `checked()` method in the domain (`src/domain/stack_suggestion/ai.rs`):
   lengths, known skills, no duplicates; unknown items are dropped, never invented.
4. The service reads the user's AI switch, calls `LlmClient::complete` outside any transaction,
   checks the reply, and otherwise uses the labelled fallback
   (`src/services/stack_suggestion.rs`).
5. A test with `FailingProvider` in `tests/llm_fallback.rs`.

Inside `src/llm/`: `ResilientLlm<P: Provider>` is the only `LlmClient` (4 calls at once, 5 s for a
slot, 10 s per attempt, one retry, JSON extracted); `OpenAiCompatibleProvider` adds room for the
model to think; `src/state/llm.rs` picks the provider from `LLM_PROVIDER`.

## Tests

- Unit tests at the bottom of the file; domain functions always have them.
- `tests/api/<name>.rs`: `memory_app()` for routes over in-memory ports, `#[sqlx::test]` with
  `pg_app()` for a fresh Postgres database (`tests/support/`).
- A model with a fixed answer: `Scripted` (`tests/support/llm.rs`).
- Several requests at once: `tests/api/user_path/concurrent.rs`.

## Before finishing

Follow `AGENTS.md` → "Before you say a task is done" and the rules in `backend/CLAUDE.md`. The
`reviewer` agent checks both.
