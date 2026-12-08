# Go Beyond Your Stack — learning paths with a transfer coach

A service that takes a developer's skills and a goal (a role, a project or a new stack), finds the
missing skills from a skill graph, builds an ordered learning path, tracks progress, and replans when
the goal changes. An LLM acts as a **transfer coach**, explaining each new skill through what the
developer already knows, and the app keeps working when the LLM fails.

**Stack:** Rust (Axum, sqlx, PostgreSQL), React client (Vite, TypeScript, TanStack Query).
**Demo video:** <!-- link -->

## The five capabilities

| Capability | Where to see it | Where it lives (`backend/src/`) |
| --- | --- | --- |
| Skill profile | Onboarding wizard; Profile: skills, levels, jobs and projects, the goal | `domain/user_skill.rs`, `domain/user_goal.rs`, `services/user.rs`, `services/user_goal.rs` |
| Gap analysis | Gap: the list of missing skills (add, remove), a project's suggestions, the skill tree | `domain/graph/`, `domain/user_gap_item/`, `services/user_gap_item.rs` |
| Learning path | Path: timeline, steps with the reason for their place, week plan | `domain/stack_plan/`, `domain/user_path/`, `services/user_path.rs` |
| Progress check | Progress: step done, level check, what comes next, what a new path version changes | `domain/path_progress_report/`, `services/path_progress_report.rs` |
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

Requirements: Docker with Compose.

```bash
cp .env.example .env          # LLM_PROVIDER=fake works with no key
docker compose up --build     # http://localhost:8080
```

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
api (Axum handlers, DTOs)  →  services (use cases)  →  domain (pure rules)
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
