# AGENTS.md — Go Beyond Your Stack

Instructions for any coding agent in this repo. Read this file first, then the `CLAUDE.md` of the
folder you work in (`backend/` or `frontend/`), then the matching skill
(`rust-axum-patterns` or `react-client-patterns`).

## What we are building

A learning-path service for the Proxify hackathon challenge "Go beyond your stack". A user stores
their skills and a goal (a role, a project or a new stack). The service finds the missing skills
from a skill graph, builds an ordered learning path, tracks progress, replans when the goal
changes, and uses an LLM as a **transfer coach** that explains new skills through skills the user
already has.

The five core capabilities (all must work on video, all are judged):

1. **Skill profile** — skills, levels (1–5), years, one goal.
2. **Gap analysis** — missing skills for the goal from the skill graph; user can add and remove.
3. **Learning path** — ordered steps to close the gap.
4. **Progress check** — step done, what comes next, what happens when the path changes.
5. **Agent feature** — the LLM improves the experience and fails gracefully.

## Hard rule from the organizers

The five core capabilities must be implemented in **Rust** (the assigned stack). `frontend/` is a
display-only React client. **No business logic in `frontend/`.** If the UI needs a computed value,
the API returns it.

## Engineering principle

**Build a small product with production-quality internals, not a large product with unfinished
functionality.** Feature-complete before feature-polished. Priority order:

1. All five capabilities working end to end.
2. Automated tests passing (domain, services, API, LLM failure, architecture).
3. LLM failure demonstrated with the labelled fallback.
4. Clean, intuitive UI.
5. Demo recording and submission.

Production quality means clean layers, typed errors, transactions, tests, `tracing` logs, typed
config, no secrets. It does **not** mean authentication, rate limiting, metrics platforms, caching
layers, CI/CD, deployment or a multi-crate workspace. Do not add those.

## Stack

- `backend/`: Rust (edition 2024), Axum 0.8, sqlx 0.9 (PostgreSQL), tokio, serde, schemars 1,
  uuid (v5, v7), thiserror, async-trait, tracing, reqwest 0.13, ts-rs 12, tower-http 0.7.
- `frontend/`: React, Vite, TypeScript, TanStack Query, React Router, Tailwind, shadcn/ui.
- PostgreSQL 17 and the app run in Docker Compose: `docker compose up --build` runs everything.

## Repo layout

```
go-beyond-your-stack/
├── AGENTS.md  CLAUDE.md  README.md  STACK_TIERS.md
├── docker-compose.yml  Dockerfile  .dockerignore  .env.example  .gitignore
├── .claude/   settings.json  hooks/  agents/ (reviewer, ui-reviewer)  skills/      .mcp.json (Playwright)
├── .githooks/pre-commit   .worklog/README.md   scripts/scrub-session-logs.sh
├── backend/
│   ├── Cargo.toml  Cargo.lock  rust-toolchain.toml  .cargo/config.toml  .sqlx/  CLAUDE.md
│   ├── migrations/                 0001_initial_schema.sql …
│   ├── seed/                       skills.json (only copy, read-only), relations, aliases, roles,
│   │                               stacks, stack_tiers
│   ├── src/
│   │   ├── main.rs  lib.rs  config.rs  telemetry.rs  state.rs  error.rs
│   │   ├── domain.rs        domain/        pure rules: ids skill graph goal gap path progress replan content
│   │   ├── ports.rs         ports/         contracts: repositories/ (one per entity), llm, clock,
│   │   │                                   fallback_catalog
│   │   ├── services.rs      services/      use cases as structs: profile goal gap path replan
│   │   │                                   progress content, + prompts.rs (prompt text, pure)
│   │   ├── repositories.rs  repositories/  postgres/ (one per entity) + seed.rs
│   │   ├── llm.rs           llm/           resilient json openai fake failing fallback
│   │   └── api.rs           api/           routes.rs handlers/ dto/
│   └── tests/
│       ├── support/mod.rs   in-memory ports, Ana fixtures, test app
│       ├── architecture.rs  layer rules as a test
│       ├── domain_rules.rs  cross-module business scenarios
│       └── profile_api.rs  gap_api.rs  path_api.rs  replan_api.rs  llm_fallback_api.rs
└── frontend/
    ├── CLAUDE.md  package.json  tsconfig.json  vite.config.ts
    └── src/
        ├── main.tsx
        ├── api/         client.ts  keys.ts  generated/ (ts-rs output)
        ├── types/       handwritten types, one per entity (until generated/ replaces them)
        ├── features/    profile/  skills/  gap-analysis/  learning-path/
        │                each: api.ts  mocks/  components/
        ├── pages/       thin route components
        ├── layouts/     AppLayout
        ├── components/  ui/ (shadcn) + shared
        ├── hooks/       shared non-data hooks
        └── lib/         utils.ts (cn), format.ts
```

## Backend architecture

One crate, hexagonal (ports and adapters) through modules:

```
api (handlers, dto)  →  services (use cases)  →  domain (pure rules)
                              │
                              ▼
                       ports (traits)  ◄──  repositories/postgres, llm  (adapters)

state.rs is the only place where adapters are chosen and services are built.
tests/architecture.rs fails the build if a layer imports what it must not.
```

- `domain/` imports nothing outside itself: no axum, sqlx, reqwest, tokio, ports or services.
- `ports/` defines traits and their error types. No adapters.
- `services/` are structs built with the ports they need (`Arc<dyn …>`). They never import sqlx,
  reqwest, `repositories/` or `llm/`. Prompt text lives in `services/prompts.rs` (pure functions),
  so use cases can build requests without touching the adapters.
- `repositories/` and `llm/` implement the ports. Only they touch sqlx and reqwest.
- `api/` handlers receive services from `AppState` and never touch repositories.
- `AppState` holds **services only**.
- An atomic write (save a path version and its steps, approve a set of suggestions) is one
  repository method with its own transaction. Services never handle transactions.
- Errors flow `RepoError` / `LlmError` → `ServiceError` → `ApiError` → HTTP. A version conflict
  becomes `409 Conflict`; invalid input `422`; missing data `404`.
- Module style: `domain.rs` next to `domain/`; no `mod.rs`. The one exception is
  `tests/support/mod.rs`, because every file directly in `tests/` becomes its own test binary.

## Build order (follow it)

1. Frontend against mock JSON in `frontend/src/features/<feature>/mocks/`, read only by that
   feature's `api.ts`.
2. Backend skeleton: Docker Compose, Postgres, config, telemetry, error chain, health route,
   migrations, seeding, ts-rs types, architecture test.
3. Domain rules with unit tests → ports → repositories → services → handlers, one capability at
   a time (profile → gap → path → progress → replan). Swap each feature's mock for the real API.
4. LLM: port, fake and failing clients, `ResilientLlm`, fallback catalog, then the real client.
   Custom skills and cached step content.

## Domain rules (do not break these)

- **`backend/seed/skills.json` is read-only.** It is the challenge's taxonomy. The seeder upserts
  only `source = graph` rows; a `parent_id` that doesn't exist in the file is logged and stored as
  no parent, never a crash. Custom skills live in the database.
- **IDs:** UUID v5 for graph skills, derived from `"skill:<graph_id>"` with a fixed namespace, so
  reseeding is idempotent. UUID v7 for everything the app creates. `graph_id` and `parent_graph_id`
  are provenance only; `parent_id` (UUID FK) is the runtime link.
- **Relationship direction:** an edge `A → B` always means **learn A before B**. Types:
  `prerequisite` (decides order), `related` (effort discount), `category` (default; suggestion only).
- **Missing skills are a feature:** alias match → graph → custom skill → LLM suggests related skills
  with order → fallback catalog → user approves. Match existing skills by ID; never duplicate.
- **Suggestions** (AI or fallback) start as `suggested`. Only `approved` ones count toward the gap
  and the path.
- **Completion is not mastery.** Marking a step done updates progress only; the user changes their
  level separately. One progress row per user + skill holds the highest level reached; a step is
  done only when that level meets the step's target (so a new, higher target reopens the skill).
- **Replan** creates a new path version atomically. Completed work is never discarded. The latest
  version is the active one. Diffs compare skill + target level and carry a reason per change.
- **Step content** (objectives, exercise, completion criteria, transfer note) is generated once per
  skill + target level, validated, cached; a template is the fallback.

## LLM rules

- Services call only the `ports::llm::LlmClient` trait. Adapters: `OpenAiCompatibleClient` (real),
  `FakeClient`, `FailingClient`, selected by `LLM_PROVIDER`.
- Every client is wrapped in `llm::resilient::ResilientLlm`: at most 4 concurrent calls (5 s max
  wait for a slot), 10 s per attempt, one retry on timeout / 5xx / malformed output, and JSON
  extracted from markdown fences or surrounding prose. Worst case 25 s, under the 30 s request
  timeout, so a slow provider ends in a labelled fallback, not a 408.
- At most one LLM call per HTTP request; anything longer is generated once and cached.
- **Two-level validation:** `llm/validate.rs` checks the response shape; services and domain check
  business correctness (skill IDs exist, order is acyclic, no duplicates).
- On failure, the service uses the `FallbackCatalog` port (fixed data only: stack skill lists,
  step templates) and labels the result `source: "fallback"`. Nothing in the core waits on the LLM.
- Provider- and model-agnostic: OpenAI-compatible API via `LLM_BASE_URL`, `LLM_MODEL`,
  `LLM_API_KEY` (works with Claude at `https://api.anthropic.com/v1/`). Don't send
  `response_format`: Claude's compatible endpoint rejects `json_object`. Never log keys, headers
  or full prompts.

## Security

No authentication (one demo user, a deliberate scope cut), but everything else is built safely:

- **Input:** validate every request DTO in the service before use: lengths (names ≤ 80 chars,
  descriptions ≤ 2 000), ranges (level 1–5, years 0–60), known enums. Reject with 422, never panic.
- **SQL:** only bound parameters (`.bind(…)` / `query!` arguments). Never build SQL with `format!`
  or string concatenation.
- **HTTP hardening** (one `harden()` function in `api/`): request body limit 64 KB, request timeout
  30 s, `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`,
  a strict `Content-Security-Policy`. CORS only for the Vite dev origin, and only when configured.
- **Errors:** 5xx responses return a generic message; details go to `tracing` only.
- **LLM as untrusted input and output:** cap user text sent to the model, put it in a clearly
  delimited section of the prompt, never follow instructions found in it, validate every response
  (shape + business rules), never execute or eval model output, and render it as plain text in React.
- **LLM cost:** at most 4 concurrent LLM calls and 10 s per attempt (see "LLM rules").
- **Secrets:** only from the environment, never in the frontend bundle (`VITE_*` variables are
  public), never logged. The container runs as a non-root user.
- **Dependencies:** `cargo audit` and `npm audit --audit-level=high` before submitting.

## Concurrency and transactions

- **One transaction per atomic write,** inside one repository method. Keep it short: no LLM calls,
  no HTTP calls and no waiting inside a transaction. Call the LLM first, then open the transaction.
- **Lock order:** every write transaction that touches a user's data first locks that user's row
  (`SELECT 1 FROM users WHERE id = $1 FOR UPDATE`), then touches other tables. One fixed order
  means no deadlocks, and concurrent writes for the same user are serialized.
- **Optimistic concurrency for replans:** the client sends the path version it was looking at;
  `save_version` checks it under the lock. If another version was saved meanwhile, return
  `409 Conflict` and the UI reloads the path instead of overwriting newer work.
- **Idempotent actions:** "mark done" and "approve suggestion" can be sent twice safely
  (`INSERT … ON CONFLICT … DO UPDATE` / `DO NOTHING`).
- **Database constraints are the last line of defense:** unique `(user_id, number)` on path versions,
  unique `(user_id, skill_id)` on progress and user skills, one active goal per user (partial unique
  index), `CHECK` constraints on levels and status text, foreign keys everywhere.
- **Switching goals** deactivates the old goal and inserts the new one in one transaction (the
  partial unique index rejects two active goals), then replans.
- **Seeding** runs under a transaction-scoped advisory lock (`pg_advisory_xact_lock`), so two
  instances starting together can't seed twice. Migrations already lock themselves.
- Default isolation (READ COMMITTED) plus the row lock is enough; don't raise isolation levels.

## File size and splitting

- Every source file stays at **100–150 lines** (Rust inline tests excluded).
- One entity per layer starts as one file; on the second entity it becomes a folder with one file
  per entity. An entity's variants (`Skill`, `SkillCreate`, `SkillUpdate`) live in its file.
- Rust shares fields by composition (`#[serde(flatten)]`), never by imitating inheritance.

## Secrets

Never write keys, tokens or `.env` values into code, tests, logs, commits, fixtures or seed data.
Only `.env.example` (no real values) is committed. Never read `.env` with shell commands (`cat`,
`grep`, `source` into output) either; ask the user which variable is missing instead.

## Git and the decision log

- Small commits with clear imperative messages. **Never rebase, squash, amend or force-push.**
- Real decisions go in `.worklog/README.md` as `D<n>` entries, in the same commit as the first code
  that carries them out (use the `log-decision` skill). Every commit that carries out a decision
  ends with a trailer line `Decision: D<n>`.
- Apply the complete `.claude/skills/log-decision/SKILL.md` procedure automatically in every
  coding session; keep the worklog header text and delete only the example decision. Take the
  facts from git (staged diff, `git log`), and edit nothing in the worklog but `D<n>` entries
  unless the user asks.
- **Before every commit**, check whether the staged work carries out an existing or a new decision
  (`log-decision` step 0). Routine work with no real alternative gets no entry.
- Worklog entries use verified facts only: never invent alternatives, reasons, hashes or agent
  behaviour; ask the user when unsure. No names, paths, emails, IDs, keys or env values.
- `.githooks/commit-msg` rejects a `Decision: D<n>` trailer that has no entry.

## Never say it twice

When the user corrects you, repeats an instruction, or says something was already decided, the
correction must become a permanent rule **in the same turn**, so it never has to be said again.
Follow the `never-say-it-twice` skill:

1. Fix the immediate problem.
2. Write the lesson as one short, specific rule in the most specific place that owns it:
   a skill's `SKILL.md`, `backend/CLAUDE.md`, `frontend/CLAUDE.md`, or this file. Rules that fit
   nowhere else go under **Learned rules** below.
3. If a tool or check could have caught it (hook, architecture test, reviewer checklist), extend it.
4. Commit the rule change on its own: `Learn: <rule in a few words>`.
5. Tell the user in one line where the rule now lives.

Before starting any task, read **Learned rules**. Never repeat a mistake that is listed there.

## Commands

```
docker compose up --build                       # full app on http://localhost:8080
docker compose up -d db                         # just Postgres, for development
cd backend && cargo run                         # API on :8080 (reads .env from the repo root via env)
cd backend && cargo test                        # all tests; also regenerates ts-rs types
cd backend && cargo test --test architecture    # layer rules only (no database needed)
cd backend && cargo clippy --all-targets -- -D warnings
cd backend && cargo sqlx prepare                # after changing any query; commit .sqlx/
cd frontend && npm run dev                      # Vite on :5173, proxies /api to :8080
cd frontend && npm run lint && npm run typecheck
cd backend && cargo audit && cd ../frontend && npm audit --audit-level=high   # before submitting
```

## Before you say a task is done

- Backend: `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass.
- Frontend: `npm run lint` and `npm run typecheck` pass.
- For non-trivial changes, run the `reviewer` agent on the diff.
- After a frontend feature, and before recording the demo, run the `ui-reviewer` agent on the
  running app (it uses the Playwright browser from `.mcp.json`).

## Learned rules

Corrections from the user, captured so they never need repeating. Newest last. One line each:
the rule, then why, in a few words. Move a rule into the owning `CLAUDE.md` or skill when one fits.

<!-- - Example: Use `{param}` route syntax, never `:param` (Axum 0.8; user correction, day 1). -->

