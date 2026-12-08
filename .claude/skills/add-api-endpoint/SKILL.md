---
name: add-api-endpoint
description: Add or change a backend API endpoint as one vertical slice, from Rust domain logic to the React api function. Use when implementing any feature that the frontend needs data or an action for.
---

# Add an API endpoint (vertical slice)

Add the route to `backend/ROUTES.md` and its shapes to `backend/DTOS.md` first; its file name is the
same in every layer (`backend/CLAUDE.md` "Naming across layers"). Then work through these steps in order. Each step keeps the "logic in Rust, display in React" rule.

## 1. Domain (backend/src/domain/)

- Write or extend the pure function that holds the rule (gap, ordering, diff, ...).
- Plain Rust types only: serde derives at most; no sqlx, axum, reqwest, tokio or ts-rs.
- Texts, labels and layout for a screen go in `backend/src/views/` (pure, imports only the domain).
- Unit tests at the bottom of the file: the normal case and at least one edge case.

## 2. Port and repository

- New data access? Add a method to the trait in `backend/src/ports/repositories/<entity>.rs`.
- Implement it in `backend/src/repositories/postgres/<entity>.rs` (bind `id.0`, map rows into
  domain types, `RepoError` on failure).
- Schema change: a new numbered file in `backend/migrations/`. Never edit an applied migration.
- Writes touching more than one table: one repository method with its own transaction.
- If the port has an in-memory version in `backend/tests/support/in_memory/`, add the method there.

## 3. Service, DTO and handler

- Add the method to the service struct in `backend/src/services/<name>.rs`: load through ports →
  call domain → save through ports. If the service needs a new port, add it to its `new(...)` and
  wire it in `src/state/`.
- AI involved: call `ports::LlmClient`, check the reply in the domain, otherwise use
  the labelled fallback, and return the source (`ai` / `fallback` / `template`).
- DTOs in `backend/src/api/dto/<entity>.rs`: `Serialize`/`Deserialize` + `TS`, `#[ts(export)]`,
  `#[serde(rename_all = "camelCase")]`, plain `Uuid` fields, `From<DomainType>`. The response holds
  everything the page shows, already computed and ordered.
- Handler in `backend/src/api/handlers/<name>.rs`: extract → call the service from `AppState` →
  map to DTO. Add its line to `backend/src/api/routes.rs`, or `routes/user.rs` for a
  `{user_id}` path (Axum 0.8 `{param}`).

## 3b. Security and concurrency check

- Validate the request DTO in the service (lengths, ranges, enums, referenced IDs exist).
- Bound parameters only. Multi-table writes: one repository method, one transaction, user row
  locked first, no LLM call inside.
- Can this action be sent twice? Make it idempotent with `ON CONFLICT`.
- Can two requests race (e.g. replans)? Use the expected-version check and return 409.
- New invariant? Back it with a constraint in the migration.

## 4. Integration test (backend/tests/)

- A service test with in-memory ports (fast, no database).
- One `#[sqlx::test]` hitting the route: happy path plus one failure (404, 422 or 409).
- If the endpoint calls the LLM, add it to `tests/llm_fallback.rs` and assert the labelled fallback.

## 5. Generate types

- Run `cargo test` in `backend/` so ts-rs writes `frontend/src/api/generated/`; keep the client's
  handwritten type in `frontend/src/types/` in step with it.

## 6. Frontend: the feature's api.ts

- In `frontend/src/features/<feature>/api.ts`, add a hook that calls `request<T>(userUrl(…))` from
  `@/api/client` (shapes: the `react-client-patterns` skill).
- Mutations: in the TanStack Query hook, invalidate the queries whose data changed.

## 7. Finish

- Backend: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (including
  `--test architecture`).
- Frontend: `npm run lint`, `npm run typecheck`; click through the page once.
- Run the `reviewer` agent, then commit. If the slice carries out a logged decision, add its
  `Decision: D<n>` trailer.
