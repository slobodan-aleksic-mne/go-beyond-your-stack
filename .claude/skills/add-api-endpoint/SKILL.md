---
name: add-api-endpoint
description: Add or change a backend API endpoint as one vertical slice, from Rust domain logic to the React api function. Use when implementing any feature that the frontend needs data or an action for, or when replacing a page's mock data with a real API call.
---

# Add an API endpoint (vertical slice)

Work through these steps in order. Each step keeps the "logic in Rust, display in React" rule.

## 1. Domain (backend/src/domain/)

- Write or extend the pure function that holds the rule (gap, ordering, diff, ...).
- Plain Rust types only: serde derives at most; no sqlx, axum, reqwest, tokio or ts-rs.
- Unit tests at the bottom of the file: the normal case and at least one edge case.

## 2. Port and repository

- New data access? Add a method to the trait in `backend/src/ports/repositories/<entity>.rs`.
- Implement it in `backend/src/repositories/postgres/<entity>.rs` (bind `id.0`, map rows into
  domain types, `RepoError` on failure).
- Schema change: `sqlx migrate add <name>` in `backend/`. Never edit an applied migration.
- Writes touching more than one table: one repository method with its own transaction.
- Run `cargo sqlx prepare` and keep `.sqlx/` in the commit.
- Add the same method to the in-memory port in `backend/tests/support/mod.rs`.

## 3. Service, DTO and handler

- Add the method to the service struct in `backend/src/services/<area>.rs`: load through ports →
  call domain → save through ports. If the service needs a new port, add it to its `new(...)` and
  wire it in `state.rs`.
- AI involved: call `ports::LlmClient`, validate business correctness, fall back through
  `FallbackCatalog`, and return the content source (`ai` / `fallback` / `template`).
- DTOs in `backend/src/api/dto/<entity>.rs`: `Serialize`/`Deserialize` + `TS`, `#[ts(export)]`,
  `#[serde(rename_all = "camelCase")]`, plain `Uuid` fields, `From<DomainType>`. The response holds
  everything the page shows, already computed and ordered.
- Handler in `backend/src/api/handlers/<area>.rs`: extract → call the service from `AppState` →
  map to DTO. Register it in `backend/src/api/routes.rs` (Axum 0.8 `{param}`).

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
- If the endpoint calls the LLM, test it with `LLM_PROVIDER=failing` too and assert the fallback.

## 5. Generate types

- Run `cargo test` in `backend/` so ts-rs writes `frontend/src/api/generated/`.

## 6. Frontend: the feature's api.ts

- In `frontend/src/features/<feature>/api.ts`, replace the mock-returning function body with
  `request<T>("/api/...")` from `@/api/client`, typed with the generated type from
  `@/api/generated/`. Keep the function name and signature so components do not change.
- Mutations: in the TanStack Query hook, invalidate the queries whose data changed.
- Delete the feature's `mocks/` file once nothing uses it.

## 7. Finish

- Backend: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (including
  `--test architecture`).
- Frontend: `npm run lint`, `npm run typecheck`; click through the page once.
- Run the `reviewer` agent, then commit. If the slice carries out a logged decision, add its
  `Decision: D<n>` trailer.
