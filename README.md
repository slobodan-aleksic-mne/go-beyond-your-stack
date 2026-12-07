# Go Beyond Your Stack — learning paths with a transfer coach

A service that takes a developer's skills and a goal (a role, a project or a new stack), finds the
missing skills from a skill graph, builds an ordered learning path, tracks progress, and replans when
the goal changes. An LLM acts as a **transfer coach**, explaining each new skill through what the
developer already knows, and the app keeps working when the LLM fails.

**Stack:** Rust (Axum, sqlx, PostgreSQL), React client (Vite, TypeScript, TanStack Query).
**Demo video:** <!-- link -->

## The five capabilities

| Capability | Where to see it | Where it lives |
| --- | --- | --- |
| Skill profile | Onboarding wizard, Profile, Change goal | `backend/src/services/profile.rs`, `services/goal.rs` |
| Gap analysis | Gap page: skill tree, add and remove, role and project goals | `backend/src/domain/gap.rs`, `services/gap.rs` |
| Learning path | Path page | `backend/src/domain/path.rs`, `services/path.rs` |
| Progress check | Progress page: done, level dialog, what comes next, version diff | `domain/progress.rs`, `domain/replan.rs` |
| Agent feature | AI on/off in the header chip; on Progress the step's AI lesson, explain-more answers and the level quiz; transfer notes, suggested skills; labelled fallbacks when off | `services/content.rs`, `services/quiz.rs`, `backend/src/llm/` |

## Extensions

Onboarding wizard, skill tree with carry-over, AI lesson and level quiz, XP / head start / badges, code
comparison in transfer notes, curated resources, dark mode and mobile layout. Design and technical
references: `docs/`.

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
LLM_MODEL=claude-sonnet-5-5                  # or claude-haiku-5-5, or your provider's model
LLM_API_KEY=<key>
```

To see the fallback, open the "AI online" chip in the header and switch the AI off (the chip then
says "AI off"): every AI feature falls back to deterministic content, labelled in the UI, and the
level quiz becomes a level picker. The switch is a demo control, enabled by config. Without it, set
`LLM_PROVIDER=failing` and restart for the same effect.

## Development

```bash
docker compose up -d db
cd backend && set -a && . ../.env && set +a && cargo run     # API on :8080
cd frontend && npm install && npm run dev                    # UI on :5173 + mock API (json-server :3001)
cd frontend && npm run dev:api                               # UI on :5173, proxies /api to Rust :8080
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
- Every LLM call goes through `ResilientLlm` (timeout, retry, validation) and has a labelled,
  deterministic fallback.

Details and reasoning: [`.worklog/README.md`](.worklog/README.md) (decision log) and
[`AGENTS.md`](AGENTS.md) (rules the coding agent follows).

## How this was built

Built with Claude Code. Agent configuration is in the repo: `AGENTS.md`, `CLAUDE.md`,
`backend/CLAUDE.md`, `frontend/CLAUDE.md`, `.claude/` (skills, reviewer agent, hooks) and
`.githooks/`. Scrubbed session logs are in `agent-logs/`.

## Known limitations

- No authentication: demo users without passwords (a deliberate scope cut; the API is user-scoped).
- English only.
- Stack plans, code comparisons and quiz fallbacks cover the stacks in the seed data; other graph
  chains get a plan generated from the skill graph.
- Curated resources are a small hand-checked list in `backend/seed/resources.json`.
- The AI on/off switch is a demo control, not a production feature.
- Until every route is in Rust, the client can still run on the temporary mock API in
  `frontend/mock-api/` (`npm run dev`); it is deleted once the Rust API serves everything.
