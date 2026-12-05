# Go Beyond Your Stack — learning paths with a transfer coach

<!-- One or two sentences: what it does and for whom. Fill in once it works. -->

A service that takes a developer's skills and a goal (a role, a project or a new stack), finds the
missing skills from a skill graph, builds an ordered learning path, tracks progress, and replans when
the goal changes. An LLM acts as a **transfer coach**, explaining each new skill through what the
developer already knows, and the app keeps working when the LLM fails.

**Stack:** Rust (Axum, sqlx, PostgreSQL), React client (Vite, TypeScript, TanStack Query).
**Demo video:** <!-- link -->

## The five capabilities

| Capability | Where to see it | Where it lives |
| --- | --- | --- |
| Skill profile | Profile page | `backend/src/services/profile.rs` |
| Gap analysis | Gap page | `backend/src/domain/gap.rs`, `services/gap.rs` |
| Learning path | Path page | `backend/src/domain/path.rs`, `services/path.rs` |
| Progress check | Path page: mark done, next step, replan diff | `domain/progress.rs`, `domain/replan.rs` |
| Agent feature | Transfer notes, suggested skills, "AI / Fallback" badges | `services/content.rs`, `backend/src/llm/` |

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

To see the fallback, set `LLM_PROVIDER=failing` and restart: every AI feature falls back to
deterministic content, labelled "Fallback" in the UI.

## Development

```bash
docker compose up -d db
cd backend && set -a && . ../.env && set +a && cargo run     # API on :8080
cd frontend && npm install && npm run dev                    # UI on :5173, proxies /api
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

<!-- Fill in honestly at the end: e.g. no authentication (one demo user), English only, … -->
