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
| LLM used in the agent feature | Claude Haiku 5.5 through Claude's OpenAI-compatible API (any compatible provider via `LLM_*`) |
| Extensions built, if any | Onboarding wizard, skill tree with carry-over, AI lesson and level quiz, XP and badges, code comparison, study plan, custom skills, dark mode, mobile layout |

## Decisions

### D1. Rust JSON API with a display-only React client
- **When:** day 1 · **Area:** architecture, interface · **Commits:** `8a28ce3`, `9866aba` · **Looking back:** held: the switch from the mock to Rust changed almost only types and a few calls.
- **Context:** the challenge accepts an API, CLI or UI, the demo must show all five capabilities on screen, and the organizers require the core to be in Rust. **Options considered:** API only; command line; web UI over a JSON API.
- **Choice:** Axum JSON API holding all business logic, with a React client that only displays what the API returns. **Why:** a UI makes the five capabilities easy to show in a 3-minute video. Trade-off: a second toolchain, and logic could leak into React; a hook and the reviewer agent check for that.
- **Agent's role:** the rule is set in the agent instructions committed here; git does not record who proposed it.

### D2. One crate, hexagonal through modules, checked by a test
- **When:** day 1 · **Area:** architecture · **Commits:** `8a28ce3`, `9866aba` · **Looking back:** held; the test caught wrong imports at once, and no second crate was missed.
- **Context:** the code is judged on how idiomatic it is, but the build window is five days. **Options considered:** a multi-crate workspace (listed as out of scope); one crate with domain, ports, services and adapters as modules.
- **Choice:** one crate; `tests/architecture.rs` fails the build when a layer imports what it must not. **Why:** clean layers without workspace overhead. Trade-off: boundaries are enforced by a test, not by the compiler.
- **Agent's role:** set in the agent instructions committed here; who proposed it is not recorded. The agent ran fmt, clippy and the architecture test before this commit.

### D3. Per-user row lock and version check instead of stricter isolation
- **When:** day 1 · **Area:** data · **Commits:** `8a28ce3`, `9866aba` · **Looking back:** held; it was simple enough to explain in one sentence.
- **Context:** replans, goal switches and "mark done" can race for the same user in PostgreSQL. **Options considered:** raise the transaction isolation level; keep READ COMMITTED with a per-user row lock, an optimistic path version check and database constraints.
- **Choice:** the second: lock the user row first in every write transaction; a stale path version returns 409 Conflict. **Why:** one lock order means no deadlocks, and newer work is never overwritten. Trade-off: every write for a user is serialized.
- **Agent's role:** set in the agent instructions committed here; who proposed it is not recorded.

### D4. Keep the skill graph read-only; missing skills come from custom and AI suggestions
- **When:** day 1 · **Area:** data · **Commits:** `8a28ce3`, `9866aba` · **Looking back:** held, though 100 skills is a small pool for project suggestions.
- **Context:** the challenge's skill graph has no Elixir or other far-stack skills, but goals need them. **Options considered:** add the missing skills to `skills.json`; keep it read-only and store custom and approved AI-suggested skills in the database.
- **Choice:** read-only graph seeded with UUID v5 IDs (idempotent reseeding); app data uses UUID v7. AI or fallback suggestions start as `suggested` and count only once approved. **Why:** the taxonomy stays the challenge's own and reseeding never duplicates. Trade-off: missing skills depend on the LLM, the fallback catalog or user input.
- **Agent's role:** set in the agent instructions and enforced by a hook that blocks edits to the file; who proposed it is not recorded.

### D5. Every LLM call is bounded and has a labelled fallback
- **When:** day 1 · **Area:** architecture · **Commits:** `8a28ce3`, `9866aba` · **Looking back:** the best early decision: every later AI feature got its fallback almost for free.
- **Context:** the agent feature is judged, including when an LLM call fails. **Options considered:** call the provider directly and surface errors; wrap every client in limits and fall back to fixed data.
- **Choice:** one OpenAI-compatible client plus fake and failing clients (chosen by `LLM_PROVIDER`), all wrapped in `ResilientLlm`: 4 concurrent calls, 10 s per attempt, one retry. Failures use the fallback catalog, labelled `fallback`. **Why:** worst case 25 s stays under the 30 s request timeout, and the failure path can be shown on purpose. Trade-off: fallback content is generic.
- **Agent's role:** set in the agent instructions committed here; who proposed it is not recorded.

### D6. Generate step content once and cache it
- **When:** day 1 · **Area:** architecture · **Commits:** `8a28ce3`, `9866aba` · **Looking back:** held; only the project and draft calls are made per user.
- **Context:** each step needs objectives, an exercise and a transfer note, and LLM calls are slow and cost money. **Options considered:** generate content on every request; generate once per skill and target level, validate and cache.
- **Choice:** at most one LLM call per HTTP request; content is cached per skill + level + home stack (day 5: the prompt names only that chain, so one user's typed skills never reach another's notes), with a template as the fallback. **Why:** repeat views are instant and cheap. Trade-off: cached content does not change with later profile edits.
- **Agent's role:** set in the agent instructions committed here; who proposed it is not recorded.

### D7. One demo user, no authentication, everything else hardened
- **When:** day 1 · **Area:** security, product · **Commits:** `8a28ce3`, `9866aba` · **Looking back:** right for the first days; on the last one D23 added a guard, still without passwords.
- **Context:** the judged scope is the five capabilities; accounts are not one of them. **Options considered:** add authentication; run with one demo user and harden input, SQL, HTTP headers, errors and LLM handling.
- **Choice:** no authentication, as a deliberate scope cut; input validation, bound SQL parameters, body and time limits, strict headers and generic 5xx messages. **Why:** time goes to the judged features. Trade-off: not usable by several people as is.
- **Agent's role:** set in the agent instructions committed here; who proposed it is not recorded.

### D8. One Docker image serves the API and the built UI
- **When:** day 1 · **Area:** tooling · **Commits:** `8a28ce3`, `9866aba` · **Looking back:** held, but the strict policy blocked two inlined fonts that only the real build showed.
- **Context:** judges must run the service locally from the README. **Options considered:** separate containers for UI and API; one image where the API serves the built React app, next to PostgreSQL in Docker Compose.
- **Choice:** a multi-stage Dockerfile and `docker compose up --build`; CORS only for the Vite dev server. **Why:** one command, one origin, and the strict Content-Security-Policy holds. Trade-off: fonts and assets must be self-hosted.
- **Agent's role:** set in the setup files committed here; who proposed it is not recorded.

### D9. Enforce agent rules with hooks, tests and skills
- **When:** day 1 · **Area:** agent setup · **Commits:** `8a28ce3`, `9866aba` · **Looking back:** worth it; the reviewer agent found the most serious bugs of the last day.
- **Context:** the coding agent writes most of the code, and written rules alone can be missed. **Options considered:** instructions in `AGENTS.md` only; instructions plus Claude Code hooks, git hooks, an architecture test, skills and reviewer agents.
- **Choice:** the second, plus a "never say it twice" rule: each correction becomes a written rule, committed as `Learn: …`. **Why:** mistakes are caught at edit or commit time. Trade-off: more configuration to maintain.
- **Agent's role:** I corrected the worklog procedure twice; the agent recorded both as `Learn:` commits and added a commit-msg hook that rejects `Decision:` trailers with no entry.

### D10. UI first, with feature mocks behind api.ts
- **When:** day 1 · **Area:** architecture, interface · **Commits:** `eb7fc2e`, `8aeead2` · **Looking back:** good for the design, replaced by D12 once the mocks grew their own logic.
- **Context:** the five capabilities must live in Rust and the React client is display-only, but no backend endpoints exist yet. The UI still has to be built and reviewed for the demo. **Options considered:** backend first; a mock HTTP layer (MSW or json-server, both on the do-not-add list); mock JSON per feature, read only by its `api.ts`, behind the real API's signatures.
- **Choice:** mock JSON behind each feature's `api.ts`. Order, next step, blocked flags and path diffs are precomputed in the JSON; mock mutations only store the user's choice or swap in a precomputed result. **Why:** pages and components never see where data comes from, so moving to the real API changes only function bodies in `api.ts`, with no extra dependency. Trade-offs: the mocks don't exercise HTTP, the request helper or real errors; handwritten types can drift from the Rust DTOs until ts-rs types replace them; the mocks only cover the demo story.
- **Agent's role:** I chose UI-first. The agent wrote the types, the demo mock data and the four `api.ts` files, and proposed precomputed path snapshots so the mocks need no path logic.

### D11. The gap API returns display-ready groups and adds custom skills in one call
- **When:** day 1 · **Area:** interface · **Commits:** `8aeead2` · **Looking back:** the custom-skill call later moved into the normal add (D20).
- **Context:** the Gap page shows missing skills in groups and lets the user add a custom skill, but React may not group, sort or filter domain data. **Options considered:** group items in React; have the API return groups in display order. For custom skills: React creates the skill, then adds it to the gap (two calls across two features); one gap endpoint that does both.
- **Choice:** `GapView` carries `groups` (id, title, description, items) in display order, and `POST /gap/custom-skills` creates the skill and adds it in one call. The separate reject call was dropped; remove covers it. **Why:** the page only renders what it gets, and adding a skill is one atomic write in Rust instead of a two-step flow that can half-fail in the browser. Trade-off: the API now owns presentation groups, so new groups need a backend change.
- **Agent's role:** the agent proposed and implemented both changes while building the Gap page; I had asked it to log only meaningful UI or architecture choices.

### D12. A temporary json-server mock API instead of mocks inside api.ts
- **When:** day 3 · **Area:** architecture, tooling · **Commits:** `10db02b` · **Looking back:** useful, but it grew to 60,000 lines; switching to Rust earlier would have found gaps sooner.
- **Context:** the mock logic in each `api.ts` had grown into a small backend (gap edits, path versions, goal switches), state lived in sessionStorage, and nothing exercised the real REST paths, HTTP errors or `request()`. Revises D10. **Options considered:** keep mocks in `api.ts`; a dev-only fetch interceptor with localStorage state; plain json-server CRUD (loses the computed behaviour or pushes it into React); json-server's module API running the existing mock logic as routes.
- **Choice:** json-server 0.17 in `frontend/mock-api/` (run by `tsx`, started by `npm run dev`, proxied at `/api`). Every route has the path the Rust handler will have; state persists in a gitignored `db.json`. `src/` only calls `request()`. `npm run dev:api` proxies to Rust. **Why:** the client is now final, so swapping to Rust changes no React code, only the proxy target. Trade-offs: four temporary dev dependencies, overriding the "no json-server" rule, and a second mock process. Everything is deleted with `mock-api/` once Rust serves every route.
- **Agent's role:** I asked for json-server; the agent flagged the rule and proposed a fetch interceptor. I chose json-server as a temporary stand-in; the agent built it on the module API so logic stays out of React.

### D13. Real framework logos from simple-icons on profile badges
- **When:** day 5 · **Area:** interface, tooling · **Commits:** `8b7b9e6` · **Looking back:** held.
- **Context:** I wanted profile badges shown as framework logos (Laravel, PHP), with a hover description and a click that opens the path's badges. The CSP blocks CDNs, and new dependencies need asking first. **Options considered:** monogram tiles (no dependency); hand-copied SVGs; the `simple-icons` npm package (CC0, about 3,000 brand logos).
- **Choice:** `simple-icons`, with only the ~40 needed logos imported by name in `components/StackLogo.tsx`. The API names the logo per stack (a slug, or none for a medal); React only draws it. **Why:** real logos, self-hosted in the bundle, no licence issue, `npm audit` clean. Trade-off: one more runtime dependency, and a logo the API names must also be imported in `StackLogo`.
- **Agent's role:** the agent stopped before adding the package and asked me to choose between it and monogram tiles; I chose simple-icons.

### D14. One `<parent>_<entity>` name through every backend layer, shared helpers per layer
- **When:** day 5 · **Area:** architecture, data · **Commits:** `ff01f4b`, `81f1ee3` · **Looking back:** helped most when working fast: every file could be guessed from its route.
- **Context:** before writing Rust, route files were grouped by root entity (22 files) while handlers, services, repositories and tables each used their own names, so one concept had up to four names. **Options considered:** group by root entity; per-segment names without the user as parent; `<parent>_<entity>` with the user counted as parent. For shared code: a generic base repository or a separate crate; a JSONB document store; small shared helpers per layer.
- **Choice:** `<parent>_<entity>` everywhere: 35 files with the same name in routes, handlers, DTOs, services, domain, repositories, tables (`user_goals`, `user_goal_id`) and tests (`tests/api/user_goal.rs`, `InMemoryUserGoalRepository`). Shared code is written once per layer (`begin_write`, `From<sqlx::Error>`, `ServiceError`, `ApiError`, extractors, `Page<T>`, `harden()`); no base trait, no crate, typed tables with constraints. **Why:** a name found in one layer finds the code in every other, with no collisions as the API grows. Trade-offs: longer names (`UserCustomSkillDraftService`), and the mock's DTO names change when ts-rs types replace the handwritten ones.
- **Agent's role:** the agent proposed per-entity route files and argued against a base repository and a JSONB column; I insisted on counting the user as a parent and on one name in every layer, tables and tests included. The agent found the `UserPath` extractor clash and renamed it `UserParam`.

### D15. 100 % test coverage and doc comments as gates
- **When:** day 5 · **Area:** testing, tooling · **Commits:** `121c73a`, `db1e7b8` · **Looking back:** kept us honest on edge cases, but coverage did not catch wrong orderings; reviews did.
- **Context:** judges read the Rust; untested branches and undocumented items are where a hackathon backend usually goes wrong. **Options considered:** test the domain only; a coverage target like 80 %; 100 % line and function coverage with `cargo-llvm-cov`, plus `missing_docs` on every item.
- **Choice:** `cargo llvm-cov --fail-under-lines 100 --fail-under-functions 100` before a task is done; `//!` on every file, `///` on every item; edge cases (limits ±1, unknown ids, conflicts, AI off) tested. The startup test runs the real binary so `main` counts. **Why:** every branch is seen run at least once, including failure paths. Trade-offs: some code is shaped for coverage (one-line log calls, no unpolled async blocks), and tests take longer.
- **Agent's role:** I asked for full coverage and comments everywhere; the agent added the gate, the startup test and the coverage notes in `backend/CLAUDE.md`, and split files that grew past 150 lines.

### D16. Hand-written stack plans move into the seed as a catalog
- **When:** day 5 · **Area:** data, architecture · **Commits:** `cd20b1e`, `05b8e87`, `bcb3efa` · **Looking back:** held; the role skills (D21) fitted in the same way.
- **Context:** the skill graph has 100 skills and no Elixir, Phoenix, Rust or Axum, so Ana's demo goal and the curated content (carry-over notes, code comparisons, exercises, resources) cannot come from it. **Options considered:** build every plan from the graph only and drop the curated content; store plans in new tables; keep the mock's plans as seed JSON loaded into memory, with plan skills stored as `skills` rows only because paths and gap items reference them.
- **Choice:** `seed/stack_plans.json` and `seed/language_goals.json` (copied from the mock); a plan skill the graph has links to it by name (`graph`), any other is a `plan` skill with a UUID v5 from `plan:<stack>:<id>`. Chains without a plan get one built from the graph. **Why:** keeps the demo and the curated notes, no new tables, idempotent reseeding. Trade-off: plans are edited as JSON, and every plan is written from a Python / Django home.
- **Agent's role:** the agent found the graph cannot carry the demo and proposed the catalog; the user had already asked for curated content and graph-built plans in AGENTS.md.

### D17. Every goal keeps its own path, recomputed from its plan
- **When:** day 5 · **Area:** data · **Commits:** `4fed7ea` · **Looking back:** half right: learned skills had to be read from saved versions, or later goals erased them.
- **Context:** switching goals and back must bring a path back where it was; gap edits, replans and "never learn twice" all change the steps. **Options considered:** store every version's full steps and read them back; store only the goal, its gap edits, completions and version numbers with a diff, and recompute the steps from the catalog plan each time (as the mock did).
- **Choice:** recompute: steps = catalog plan + gap edits, fitted to the profile and to skills finished on other goals; a step is done when its skill's reached level meets the target. Versions count per goal and store their diff; steps are still saved per version for history. **Why:** one source of truth for the order, so a seed fix reaches every user; switching back is free. Trade-off: a plan change in the seed can change a running path.
- **Agent's role:** the agent proposed porting the mock's engine and the per-goal numbering (migration 0003); the user asked for it to run in Rust route by route.

### D18. A level the user sets for a learned skill is kept apart from progress
- **When:** day 5 · **Area:** data · **Commits:** `ef4212f` · **Looking back:** held.
- **Context:** the level dialog after a step saves the user's level for a skill the path taught; Profile's `PATCH …/skills/{skill_id}` only knew profile skills (404). **Options considered:** add the skill to `user_skills`; raise `skill_completions.level_reached`; a separate `skill_completions.level_set`.
- **Choice:** `level_set` (migration 0004); the profile PATCH falls back to it for a skill whose step is done. **Why:** a profile skill is "already known", so the plan would drop the finished step; `level_reached` decides which steps are done and only rises. Completion is not mastery.
- **Agent's role:** the agent found the 404 while testing the progress report and chose the column; the user had set the rule that the level is the user's to set.

### D19. Haiku through one OpenAI-compatible adapter; a second provider only on the roadmap
- **When:** day 5 · **Area:** architecture · **Commits:** `54d886c` · **Looking back:** held, after one fix. With the real model most replies were cut off: Haiku 5.5 thinks before it answers, and that counts toward `max_tokens`. The fake provider could not show it. With room added, 18 of 18 calls in a check over five goals worked at the first attempt, in 3–7 s
- **Context:** the AI layer needs a model, and a plan for when the provider fails. **Options considered:** Haiku, Sonnet or Opus; one provider, or a second provider as an automatic fallback; retries in each adapter, or one wrapper over a small `Provider` trait.
- **Choice:** Haiku (`claude-haiku-5-5`) through the OpenAI-compatible endpoint. Inside `llm/`, a `Provider` trait (real, fake, failing) sits under `ResilientLlm`, the only `LlmClient` services get (D5). No second provider: a failure shows the labelled template. **Why:** the replies are short JSON, and Haiku answers well within 10 s per attempt. A second provider adds a key, cost and another failure mode, and the fixed fallback already covers an outage. Trade-off: the lessons are plainer than a larger model's.
- **Agent's role:** the agent proposed the layering. The user asked to see the architecture before any code, chose Haiku and asked for a fallback provider. Then agreed with the agent that it is only named as the next step (one more `Provider`), not built.

### D20. Custom skill drafts are stored, never changed, and saved with the gap add
- **When:** day 5 · **Area:** data · **Commits:** `b2cef92` · **Looking back:** held.
- **Context:** a custom skill needs a description, prerequisites, hours and a checklist, from the AI or a labelled template, which the user may edit before adding it. **Options considered:** send the draft back with the add and store it only on the gap item; store drafts as their own rows and edit them in place; store them write-once.
- **Choice:** route 26 stores each draft as its own row (`user_custom_skill_drafts`); a gap item points at the draft its step is built from. A draft never changes: edited words become a new draft (source `user`), stored by the gap add in its own transaction, and a draft only adds the skill it was made for. **Why:** the step stays reproducible at every replan, the AI's label stays honest, and a refused add leaves nothing behind. Trade-off: an extra table, and drafts that are never added stay stored.
- **Agent's role:** the agent first edited drafts in place; its reviewer agent found that this could rewrite a step already in the gap and broke the one-transaction rule, and the agent changed it to write-once.

### D21. The goal type decides the skills, not only the label
- **When:** day 5 · **Area:** data, scope · **Commits:** `d7f5753`, `31d908e` · **Looking back:** should have been there from day 1: the requirement was only read closely on the last day.
- **Context:** a role, a project and a stack goal on one stack all gave the same gap. **Options considered:** leave it; let the AI pick every skill; keep the stack's plan as the base and let the role or project add to it.
- **Choice:** a role adds 2–5 fixed skills from the seed, straight into the gap; a project's description gives AI suggestions the user approves, with a labelled keyword fallback. **Why:** what a role needs is the same for everyone, so it needs no AI; a project is different every time. Trade-off: the role lists are our own judgement, and suggestions are limited to the graph's 100 skills.
- **Agent's role:** the user asked whether role and project were "just a type". The agent confirmed that they were, proposed this design, and the user approved it.

### D22. CV import is cut
- **When:** day 5 · **Area:** scope · **Commits:** `a70686d` · **Looking back:** right; nobody needs it to judge the five capabilities.
- **Context:** the mock could import skills, roles and projects from a CV; the Rust API could not yet. **Options considered:** add a PDF crate (`pdf-extract`) and an upload route; text files or a sample CV only; cut it.
- **Choice:** cut it from the contract, the client and the mock. **Why:** none of the five capabilities needs it, and the time goes into making role and project goals matter (D21). Trade-off: users type their skills and roles in.
- **Agent's role:** the agent first recommended the crate, then advised against it as the deadline came closer. The user asked whether the feature was needed at all and decided to drop it.

### D23. A profile belongs to its browser: a secret cookie and one guard, no passwords
- **When:** day 5 · **Area:** security, data · **Commits:** `7b5fa2f`, `b538ba8` · **Looking back:** should have come earlier: the guard itself was small, but it showed two leaks nobody had looked for.
- **Context:** whoever knew a user's id could read and change their data, and custom skills were shared rows: others found their names, and deleting the creator deleted them for everyone. Revises D7. **Options considered:** leave it as a known limit; accounts with passwords; signed tokens (JWT); a random key per browser.
- **Choice:** a random key in an `HttpOnly`, `SameSite=Strict` cookie, stored only as a hash. `UserParam`, the one way a handler gets a user's id, checks it: 401 when signed out, 404 for anyone else's id. Custom skills are private to their creator. **Why:** it closes the holes with no new screens and no new crate, and a new route cannot forget it. Trade-off: clearing the cookies loses the profile, profiles from before belong to no browser, the demo user stays shared, and a page on the same site could still plant its own key.
- **Agent's role:** the user asked for the guard, stopped the agent to review the plan and the file names, and had both custom skill holes, which the agent found on the way, fixed too. Its reviewer agent then found that project descriptions could still reach shared AI text. The agent had advised pushing and recording first.

### D24. SQL is checked when the project compiles
- **When:** day 5 · **Area:** data, tooling · **Commits:** `38576b0` · **Looking back:** it paid off at once: the compiler found a project column that may be empty, which the code read as always filled.
- **Context:** the queries were plain text read into tuples, so a wrong column or two swapped fields only showed when a test ran them. **Options considered:** keep them and rely on the tests; `query!` with a live database at build time; `query!` with the saved schema.
- **Choice:** `query!` and `query_as!` with named rows, checked against the committed `.sqlx/`. **Why:** mistakes show at compile time, and a build still needs no database. Trade-off: `.sqlx/` must be refreshed after each query or migration change (one script).
- **Agent's role:** the agent named it as the main thing missing for idiomatic Rust but advised waiting until after the deadline. The user decided to do it now; the agent did it on a separate branch.

### D25. Screen texts get their own layer
- **When:** day 5 · **Area:** architecture · **Commits:** `2f4897c` · **Looking back:** too early to say.
- **Context:** the pure rules in `domain/` also built what the screens show (labels, sentences, the tree's layout), so the rules were harder to find. **Options considered:** leave it; build the texts in the DTOs; a pure `views/` layer between services and domain.
- **Choice:** `views/`, which may import only `domain/`; the architecture test checks both directions. **Why:** the texts stay in Rust with their unit tests, and `domain/` is mostly rules. Trade-off: one more layer, and diff lines stored with a path version and validation messages stay in `domain/`.
- **Agent's role:** the agent named the mix as a weak spot and advised waiting until after the deadline. The user decided to do it now; the agent moved the code.

## Anything else
Known limitations and what comes next are in the main `README.md`.
