# Go Beyond Your Stack — learning paths with a transfer coach

A service that takes a developer's skills and a goal (a role, a project or a new stack), finds the
missing skills from a skill graph, builds an ordered learning path, tracks progress, and replans when
the goal changes. An LLM acts as a **transfer coach**, explaining each new skill through what the
developer already knows, and the app keeps working when the LLM fails.

**Stack:** Rust (Axum, sqlx, PostgreSQL), React client (Vite, TypeScript, TanStack Query).
**Demo video:** [2:59, with captions](https://slobodan-aleksic-mne.github.io/go-beyond-your-stack/demo.html)

## The five capabilities

| Capability | Where to see it | Where it lives (`backend/src/`) |
| --- | --- | --- |
| Skill profile | Onboarding wizard; Profile: skills, levels, jobs and projects, the goal | `domain/user_skill.rs`, `domain/user_goal.rs`, `services/user.rs`, `services/user_goal.rs` |
| Gap analysis | Gap: the list of missing skills (add, remove), a project's suggestions, the skill tree | `domain/graph/`, `domain/user_gap_item/`, `views/skill_tree/`, `services/user_gap_item.rs` |
| Learning path | Path: timeline, steps with the reason for their place, week plan | `domain/stack_plan/`, `domain/user_path/`, `views/user_path/`, `services/user_path.rs` |
| Progress check | Progress: step done, level check, what comes next, what a new path version changes | `domain/skill_completion.rs`, `domain/user_path/change.rs`, `views/path_progress_report/`, `services/path_progress_report.rs` |
| Agent feature | The table below; the "AI online" chip in the header switches it off | `llm/`, `services/prompts.rs`, `services/skill_content.rs`, `services/project_skill.rs` |

The goal type decides the skills: a **new stack** brings its plan, a **role** adds 2–5 skills of its
own, and a **project** gets skills suggested from its description, which you approve.

### What the AI changes

| Where | With the AI | Switched off or failing |
| --- | --- | --- |
| A step's notes | Explains the new skill through what you know, with a lesson | A labelled template |
| Explain more | Answers three fixed questions | Not offered; a failed call says why |
| Level check | A five-question quiz suggests your level | You pick the level |
| Project goal | Suggests skills from the description | Matches its words, labelled |
| Choosing a stack | Up to three stacks with reasons | Matches the words, labelled |
| Custom skill | Drafts it with a checklist | A labelled template |

Every reply is checked before it is used, and suggested skills must exist in the skill graph. The
model never scores a quiz, never writes a link and never runs code.

## Extensions

Onboarding wizard, skill tree with carry-over, AI lesson and level quiz, XP / head start / badges, code
comparison in transfer notes, curated resources, dark mode and mobile layout. Design and technical
references: `docs/`; the demo step by step: [`docs/DEMO.md`](docs/DEMO.md).

## Run it locally

Requirements: Docker with Compose, and ports 8080 and 5432 free (stop a local PostgreSQL first).

```bash
cp .env.example .env          # LLM_PROVIDER=fake works with no key
docker compose up --build     # http://localhost:8080
```

Without a key, the AI features show built-in sample answers. Add a key to see the real lessons and
quizzes, or watch them in the demo video.

To use a real model, set in `.env` (any OpenAI-compatible API, including a local Ollama):

```
LLM_PROVIDER=real
LLM_BASE_URL=https://api.anthropic.com/v1/   # Claude; or https://api.openai.com/v1, or Ollama
LLM_MODEL=claude-haiku-5-5                   # or your provider's model
LLM_API_KEY=<key>
```

To see the fallback, open the "AI online" chip in the header and switch the AI off (the chip then
says "AI off"): every AI feature falls back to fixed content, labelled in the UI, and the level quiz
becomes a level picker. Setting `LLM_PROVIDER=failing` and restarting shows a full outage.

## Development

```bash
docker compose up -d db
cd backend && set -a && . ../.env && set +a && cargo run     # API on :8080
cd frontend && npm install && npm run dev                    # UI on :5173, proxies /api to Rust :8080
```

Tests:

```bash
cd backend && cargo test                        # domain, services, API, architecture
cd backend && cargo test --test architecture    # layer rules only
cd frontend && npm run lint && npm run typecheck
```

## Architecture

```
api (Axum handlers, DTOs)  →  services (use cases)  →  views (screen texts)  →  domain (pure rules)
                                     │
                                     ▼
                              ports (traits)  ◄──  repositories/postgres, llm (adapters)
```

- One Rust crate, hexagonal through modules. `tests/architecture.rs` fails the build if a layer
  imports something it must not.
- All business logic is in Rust; the React app only displays what the API returns.
- Knowing a user's id opens nothing: one guard (`api/extract/user_param.rs`) checks the browser's
  secret cookie on every user route.
- Every LLM call goes through `ResilientLlm` (timeout, retry, validation) and has a labelled,
  deterministic fallback.

### Where to start reading

Six files in `backend/` show how the service works, from the rules to the failure handling:

| File | What it shows |
| --- | --- |
| [`src/domain/user_gap_item/missing.rs`](backend/src/domain/user_gap_item/missing.rs) | A pure domain rule: which skills are missing, and where each one comes from |
| [`src/services/user_path.rs`](backend/src/services/user_path.rs) | A use case: building the path, and replanning without losing finished steps |
| [`src/repositories/postgres/user_path.rs`](backend/src/repositories/postgres/user_path.rs) | Path versions in Postgres: one transaction, and a conflict when the path changed meanwhile |
| [`src/llm/resilient.rs`](backend/src/llm/resilient.rs) | The wrapper around every LLM call: a limit on calls at once, a timeout and one retry |
| [`src/services/skill_content.rs`](backend/src/services/skill_content.rs) | An AI feature from start to end: ask, check, cache, or show the labelled template |
| [`tests/llm_fallback.rs`](backend/tests/llm_fallback.rs) | Every AI feature with a provider that always fails |

The whole API is one table in [`src/api/routes.rs`](backend/src/api/routes.rs) and
[`routes/user.rs`](backend/src/api/routes/user.rs).

There are many files on purpose: each entity (a skill, a goal, a path) has its own file in each layer
it needs, kept to about 150 lines plus tests. The same name leads you through the layers: `user_path`
is in `domain/`, `services/`, `repositories/postgres/` and `api/`. Screen texts (`views/`) and the
API's JSON (`api/dto/`) are separate too. That costs some mapping code, but changing how a screen is
built cannot change the API by accident.

SQL is checked when the project compiles (`sqlx::query!`), against the schema saved in
`backend/.sqlx/`, so a build needs no database. The tests run it against a real Postgres.

Details and reasoning: [`.worklog/README.md`](.worklog/README.md) (decision log) and
[`AGENTS.md`](AGENTS.md) (rules the coding agent follows).

## How this was built

Built with Claude Code. Agent configuration is in the repo: `AGENTS.md`, `CLAUDE.md`,
`backend/CLAUDE.md`, `frontend/CLAUDE.md`, `.claude/` (skills, reviewer agent, hooks) and
`.githooks/`. Scrubbed session logs are in `agent-logs/`.

## Known limitations

- No accounts or passwords: a profile belongs to the browser that created it (a secret cookie), so
  clearing the cookies loses it. The demo user is shared: opening the demo starts it over and signs other browsers out of it.
- English only.
- Stack plans, code comparisons and quiz fallbacks cover the stacks in the seed data; other graph
  chains get a plan generated from the skill graph.
- Curated links and the skills each role adds are hand-picked lists in `backend/seed/`.
- AI suggestions are limited to the skill graph's 100 skills; anything else is added as a custom
  skill.
- `cargo audit` lists two entries: SQLite (only in the lock file, never compiled) and `chrono`
  (unmaintained, no known vulnerability).

## What's next

- A second AI provider as an automatic fallback: one more `Provider` next to the current ones.
- CV import, learning a skill for one specific job, accounts.
