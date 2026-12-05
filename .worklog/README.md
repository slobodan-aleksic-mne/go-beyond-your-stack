# Work log

Record the decisions that shaped your solution, and why you made them. Pick real choices you had to weigh, not every small step. Judges and reviewers read this alongside your code, demo and agent files.

Keep it short: a few lines per field is enough. Don't put your name or other personal details in this file.

## Linking decisions to your git history

Every decision must be traceable in your commits. Follow these three rules:

1. **Give each decision an ID**: `D1`, `D2`, `D3`, and so on, in the order you make them.
2. **Log it when you make it.** Add the entry to this file in the same commit as the first code that carries the decision out, or in an earlier commit. Don't write the log at the end.
3. **Tag every commit that carries the decision out** with a trailer on the last line of the commit message:

   ```
   Add retry wrapper for outbound HTTP calls

   Decision: D4
   ```

   A commit that carries out more than one decision gets one trailer line per decision.

Don't squash, rebase or force-push your history, because that removes the link between this log and your code.

Check your links before you submit:

```
git log --grep="Decision: D4" --oneline
git log --oneline -- .worklog/README.md
```

The first command should list the commits for that decision. The second should show this file growing over the five days, not appearing in one commit at the end.

## About your build

| | |
|---|---|
| Stack you built in | Rust (Axum, sqlx, PostgreSQL); React display-only client |
| Interface (API, CLI, UI, other) | Web UI + JSON API |
| Coding agent(s) and model(s) | Claude Code (Claude Opus 5.5 in the commits it co-authored) |
| LLM used in the agent feature | |
| Extensions built, if any | None yet |

## Decisions

### D1. Rust JSON API with a display-only React client

- **When:** day 1
- **Area:** architecture, interface
- **Context:** the challenge accepts an API, CLI or UI, the demo must show all five capabilities on screen, and the organizers require the core to be in Rust.
- **Options considered:** API only; command line; web UI over a JSON API.
- **Choice:** Axum JSON API holding all business logic, with a React client that only displays what the API returns.
- **Why:** a UI makes the five capabilities easy to show in a 3-minute video. Trade-off: a second toolchain, and logic could leak into React; a hook and the reviewer agent check for that.
- **Agent's role:** the rule is set in the agent instructions committed here; git does not record who proposed it.
- **Commits:** `8a28ce3`, `9866aba`
- **Looking back:** TBD

### D2. One crate, hexagonal through modules, checked by a test

- **When:** day 1
- **Area:** architecture
- **Context:** the code is judged on how idiomatic it is, but the build window is five days.
- **Options considered:** a multi-crate workspace (listed as out of scope); one crate with domain, ports, services and adapters as modules.
- **Choice:** one crate; `tests/architecture.rs` fails the build when a layer imports what it must not.
- **Why:** clean layers without workspace overhead. Trade-off: boundaries are enforced by a test, not by the compiler.
- **Agent's role:** set in the agent instructions committed here; who proposed it is not recorded. The agent ran fmt, clippy and the architecture test before this commit.
- **Commits:** `8a28ce3`, `9866aba`
- **Looking back:** TBD

### D3. Per-user row lock and version check instead of stricter isolation

- **When:** day 1
- **Area:** data
- **Context:** replans, goal switches and "mark done" can race for the same user in PostgreSQL.
- **Options considered:** raise the transaction isolation level; keep READ COMMITTED with a per-user row lock, an optimistic path version check and database constraints.
- **Choice:** the second: lock the user row first in every write transaction; a stale path version returns 409 Conflict.
- **Why:** one lock order means no deadlocks, and newer work is never overwritten. Trade-off: every write for a user is serialized.
- **Agent's role:** set in the agent instructions committed here; who proposed it is not recorded.
- **Commits:** `8a28ce3`, `9866aba`
- **Looking back:** TBD

### D4. Keep the skill graph read-only; missing skills come from custom and AI suggestions

- **When:** day 1
- **Area:** data
- **Context:** the challenge's skill graph has no Elixir or other far-stack skills, but goals need them.
- **Options considered:** add the missing skills to `skills.json`; keep it read-only and store custom and approved AI-suggested skills in the database.
- **Choice:** read-only graph seeded with UUID v5 IDs (idempotent reseeding); app data uses UUID v7. AI or fallback suggestions start as `suggested` and count only once approved.
- **Why:** the taxonomy stays the challenge's own and reseeding never duplicates. Trade-off: missing skills depend on the LLM, the fallback catalog or user input.
- **Agent's role:** set in the agent instructions and enforced by a hook that blocks edits to the file; who proposed it is not recorded.
- **Commits:** `8a28ce3`, `9866aba`
- **Looking back:** TBD

### D5. Every LLM call is bounded and has a labelled fallback

- **When:** day 1
- **Area:** architecture
- **Context:** the agent feature is judged, including when an LLM call fails.
- **Options considered:** call the provider directly and surface errors; wrap every client in limits and fall back to fixed data.
- **Choice:** one OpenAI-compatible client plus fake and failing clients (chosen by `LLM_PROVIDER`), all wrapped in `ResilientLlm`: 4 concurrent calls, 10 s per attempt, one retry. Failures use the fallback catalog, labelled `fallback`.
- **Why:** worst case 25 s stays under the 30 s request timeout, and the failure path can be shown on purpose. Trade-off: fallback content is generic.
- **Agent's role:** set in the agent instructions committed here; who proposed it is not recorded.
- **Commits:** `8a28ce3`, `9866aba`
- **Looking back:** TBD

### D6. Generate step content once and cache it

- **When:** day 1
- **Area:** architecture
- **Context:** each step needs objectives, an exercise and a transfer note, and LLM calls are slow and cost money.
- **Options considered:** generate content on every request; generate once per skill and target level, validate and cache.
- **Choice:** at most one LLM call per HTTP request; content is cached per skill + level, with a template as the fallback.
- **Why:** repeat views are instant and cheap. Trade-off: cached content does not change with later profile edits.
- **Agent's role:** set in the agent instructions committed here; who proposed it is not recorded.
- **Commits:** `8a28ce3`, `9866aba`
- **Looking back:** TBD

### D7. One demo user, no authentication, everything else hardened

- **When:** day 1
- **Area:** security, product
- **Context:** the judged scope is the five capabilities; accounts are not one of them.
- **Options considered:** add authentication; run with one demo user and harden input, SQL, HTTP headers, errors and LLM handling.
- **Choice:** no authentication, as a deliberate scope cut; input validation, bound SQL parameters, body and time limits, strict headers and generic 5xx messages.
- **Why:** time goes to the judged features. Trade-off: not usable by several people as is.
- **Agent's role:** set in the agent instructions committed here; who proposed it is not recorded.
- **Commits:** `8a28ce3`, `9866aba`
- **Looking back:** TBD

### D8. One Docker image serves the API and the built UI

- **When:** day 1
- **Area:** tooling
- **Context:** judges must run the service locally from the README.
- **Options considered:** separate containers for UI and API; one image where the API serves the built React app, next to PostgreSQL in Docker Compose.
- **Choice:** a multi-stage Dockerfile and `docker compose up --build`; CORS only for the Vite dev server.
- **Why:** one command, one origin, and the strict Content-Security-Policy holds. Trade-off: fonts and assets must be self-hosted.
- **Agent's role:** set in the setup files committed here; who proposed it is not recorded.
- **Commits:** `8a28ce3`, `9866aba`
- **Looking back:** TBD

### D9. Enforce agent rules with hooks, tests and skills

- **When:** day 1
- **Area:** agent setup
- **Context:** the coding agent writes most of the code, and written rules alone can be missed.
- **Options considered:** instructions in `AGENTS.md` only; instructions plus Claude Code hooks, git hooks, an architecture test, skills and reviewer agents.
- **Choice:** the second, plus a "never say it twice" rule: each correction becomes a written rule, committed as `Learn: …`.
- **Why:** mistakes are caught at edit or commit time. Trade-off: more configuration to maintain.
- **Agent's role:** I corrected the worklog procedure twice; the agent recorded both as `Learn:` commits and added a commit-msg hook that rejects `Decision:` trailers with no entry.
- **Commits:** `8a28ce3`, `9866aba`
- **Looking back:** TBD

### D10. UI first, with feature mocks behind api.ts

- **When:** day 1
- **Area:** architecture, interface
- **Context:** the five capabilities must live in Rust and the React client is display-only, but no backend endpoints exist yet. The UI still has to be built and reviewed for the demo.
- **Options considered:** build the backend first and the UI once endpoints exist; put a mock HTTP layer in front of the client (MSW or json-server, both on the project's do-not-add list); keep mock JSON per feature, read only by that feature's `api.ts`, behind the function signatures the real API will have.
- **Choice:** mock JSON behind each feature's `api.ts`. Order, next step, blocked flags and path diffs are precomputed in the JSON; mock mutations only store the user's choice or swap in a precomputed result.
- **Why:** pages and components never see where data comes from, so moving to the real API changes only function bodies in `api.ts`, with no extra dependency. Trade-offs: the mocks don't exercise HTTP, the request helper or real errors; handwritten types can drift from the Rust DTOs until ts-rs types replace them; the mocks only cover the demo story.
- **Agent's role:** I chose UI-first and named the decision; the build order and the "only `api.ts` reads mocks" rule were already in the agent instructions. The agent wrote the entity types, the mock data for the demo story and the four `api.ts` files, and proposed precomputed path snapshots so the mocks need no path logic. It asked for the decision ID and day instead of guessing.
- **Commits:** `eb7fc2e`
- **Looking back:** TBD

### D11. The gap API returns display-ready groups and adds custom skills in one call

- **When:** day 1
- **Area:** interface
- **Context:** the Gap page shows missing skills in groups and lets the user add a custom skill, but React may not group, sort or filter domain data.
- **Options considered:** group items in React; have the API return groups in display order. For custom skills: React creates the skill, then adds it to the gap (two calls across two features); one gap endpoint that does both.
- **Choice:** `GapView` carries `groups` (id, title, description, items) in display order, and `POST /gap/custom-skills` creates the skill and adds it in one call. The separate reject call was dropped; remove covers it.
- **Why:** the page only renders what it gets, and adding a skill is one atomic write in Rust instead of a two-step flow that can half-fail in the browser. Trade-off: the API now owns presentation groups, so new groups need a backend change.
- **Agent's role:** the agent proposed and implemented both changes while building the Gap page; I had asked it to log only meaningful UI or architecture choices.
- **Commits:** this commit (hash added in a later commit)
- **Looking back:** TBD

## Anything else

Optional: known limitations, shortcuts you took because of the five-day window, or what you'd build next.
