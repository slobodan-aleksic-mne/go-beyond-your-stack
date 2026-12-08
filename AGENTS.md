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

**Design reference:** `docs/Go-Beyond-Your-Stack-Design-Review-v3.pdf` (every screen, its states and
what to change when building) and `docs/Go-Beyond-Your-Stack-Business-and-Technical-Case.pdf`
(scope, data model, API, AI, locks, roadmap, demo script). Read the page for a screen before
building it. The PDFs show the look; the rules in this file and the `CLAUDE.md` files win when they
differ.

The five core capabilities (all must work on video, all are judged):

1. **Skill profile** — skills, levels (1–5), years of experience, one goal: a **role**, a
   **project** or a **new stack**.
2. **Gap analysis** — missing skills for the goal from the skill graph; user can add and remove
   skills on the gap page itself.
3. **Learning path** — ordered steps to close the gap.
4. **Progress check** — step done, what comes next, what happens when the path changes.
5. **Agent feature** — the LLM improves the experience and fails gracefully.

Screens (see the design PDF): onboarding wizard (first visit), Profile (with Change goal), Gap
(stack, role or project goal), Path, Progress (with the level dialog and version diffs), and the
AI menu on the "AI online / AI off" chip in the header (the AI assistance switch). AI content
appears inline where it is used. There is no chat, no coach panel and no separate coach page.

Extensions (they break ties and must be shown in the video): onboarding wizard, skill tree with
carry-over, AI lesson and level quiz, XP / head start / badges, code comparison in transfer notes, curated
resources, dark mode and mobile layout.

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
config, no secrets. It does **not** mean accounts and passwords, rate limiting, metrics platforms, caching
layers, CI/CD, deployment or a multi-crate workspace. Do not add those.

## Stack

- `backend/`: Rust (edition 2024), Axum 0.8, sqlx 0.9 (PostgreSQL), tokio, serde,
  uuid (v5, v7), thiserror, async-trait, tracing, reqwest 0.13, ts-rs 12, tower-http 0.7.
- `frontend/`: React, Vite, TypeScript, TanStack Query, React Router, Tailwind, shadcn/ui.
- PostgreSQL 17 and the app run in Docker Compose: `docker compose up --build` runs everything.

## Repo layout

```
go-beyond-your-stack/
├── AGENTS.md  CLAUDE.md  README.md  CHALLENGE.md  STACK_TIERS.md
├── docs/      design review PDF + technical and business case PDF (references, read-only)
├── docker-compose.yml  Dockerfile  .dockerignore  .env.example  .gitignore
├── .claude/   settings.json  hooks/  agents/ (reviewer, ui-reviewer)  skills/      .mcp.json (Playwright)
├── .githooks/pre-commit   .worklog/README.md   scripts/scrub-session-logs.sh
├── backend/
│   ├── Cargo.toml  Cargo.lock  rust-toolchain.toml  .cargo/config.toml  CLAUDE.md  ROUTES.md  DTOS.md
│   ├── migrations/                 0001_initial_schema.sql …
│   ├── seed/                       skills.json (only copy, read-only), skill_kinds.json,
│   │                               stack_plans (with the curated links), language_goals, role_skills,
│   │                               project_keywords, code_snippets, job_titles, stack_tiers
│   ├── src/
│   │   ├── main.rs  lib.rs  config.rs  telemetry.rs  state.rs  error.rs
│   │   ├── domain.rs        domain/        entity types (<parent>_<entity>) + rules: graph stack_plan paging validation
│   │   ├── views.rs         views/         what the screens show: texts, labels, layout (pure)
│   │   ├── ports.rs         ports/         contracts: repositories/ (one per entity), llm, clock
│   │   ├── services.rs      services/      use cases as structs, one per route file (backend/
│   │   │                                   CLAUDE.md "Naming across layers"), + prompts.rs
│   │   ├── repositories.rs  repositories/  postgres/ (one per stored entity) + seed.rs
│   │   ├── llm.rs           llm/           resilient json openai fake failing
│   │   └── api.rs           api/           routes.rs (one table) handlers/ dto/ (32 files each), extract
│   │                                       paging hardening
│   └── tests/
│       ├── architecture.rs  layer rules as a test
│       ├── domain_rules.rs  cross-entity business scenarios
│       ├── llm_fallback.rs  every AI spot with the failing client
│       ├── api.rs  api/     one API test binary, one file per handler file (user_goal.rs …)
│       └── support/         mod.rs (test app), ana.rs, in_memory/ (InMemory<Name>Repository)
└── frontend/
    ├── CLAUDE.md  package.json  tsconfig.json  vite.config.ts
    └── src/
        ├── main.tsx
        ├── api/         client.ts  keys.ts  generated/ (ts-rs output)
        ├── types/       the client's types, one per entity, same shapes as generated/
        ├── features/    onboarding/ profile/ skills/ experience/ gap-analysis/ learning-path/ progress/
        │                schedule/ ai/ journey/; each: api.ts  components/
        ├── pages/       thin route components
        ├── layouts/     AppLayout
        ├── components/  ui/ (shadcn) + shared
        ├── hooks/       shared non-data hooks
        └── lib/         utils.ts (cn), format.ts
```

## Backend architecture

One crate, hexagonal (ports and adapters) through modules:

```
api (handlers, dto)  →  services (use cases)  →  views (screen texts)  →  domain (pure rules)
                              │
                              ▼
                       ports (traits)  ◄──  repositories/postgres, llm  (adapters)

state.rs is the only place where adapters are chosen and services are built.
tests/architecture.rs fails the build if a layer imports what it must not.
```

- `domain/` imports nothing outside itself: no axum, sqlx, reqwest, tokio, ports or services.
- `views/` turns the domain's facts into what a screen shows (texts, labels, layout): pure functions
  that import only `domain/`. `domain/` never imports `views/`. A rule never goes in a view.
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

## Build order (how it was built)

1. Frontend against a temporary json-server mock API (D12), deleted once Rust served every route.
2. Backend skeleton: Docker Compose, Postgres, config, telemetry, error chain, health route,
   migrations, seeding, ts-rs types, architecture test.
3. Domain rules with unit tests → ports → repositories → services → handlers, one capability at
   a time (profile → gap → path → progress → replan), at the paths in `backend/ROUTES.md`.
4. LLM: port, fake and failing providers, `ResilientLlm`, labelled fallbacks, then the real one.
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
- **Missing skills are a feature:** graph search → custom skill → the LLM drafts it (or a labelled
  template) → the user reviews and adds it. Match existing skills by ID; never duplicate.
- **Suggestions** (AI or fallback) start as `suggested`. Only `approved` ones count toward the gap
  and the path.
- **Completion is not mastery.** Marking a step done updates progress only; the user changes their
  level separately. One progress row per user + skill holds the highest level reached; a step is
  done only when that level meets the step's target (so a new, higher target reopens the skill).
- **Replan** creates a new path version atomically. Completed work is never discarded. The latest
  version is the active one. Diffs compare skill + target level and carry a reason per change.
- **Step content** (objectives, exercise, completion criteria, transfer note) is generated once per
  skill + target level, validated, cached; a template is the fallback.
- **Code comparison:** a step with no hand-written code still shows one: a language step the
  same small task in the home language and the new one; a framework step the same small feature
  (a /health check) in a framework the user knows (same kind first: server or UI) and the new one.
  Fixed snippets only; the LLM never writes or runs code.
- **Goals** have a type: `role`, `project` or `stack`. A stack or role resolves to its skills from
  the seed's plans and the graph; those enter the gap directly. A project has no seed
  entry: the LLM proposes skills from the description, each validated against the graph, all
  `suggested`. If the LLM fails, match the description's words to graph names and keywords and label
  the result `fallback`. All three end as one set of target skills
  with levels; the gap is that set plus its prerequisites, minus what the user has.
- **Changing the goal** has a dry-run preview (`POST …/goal-previews`: no writes, no lock) that
  shows what the next path version keeps, adds and drops. Switching then replans as usual.
- **Gap add and remove:** removing a skill sets `status = removed` (kept for history, never a
  delete); adding a graph or custom skill upserts it as `approved` with `source = user`. Once a
  path exists the gap stays editable: each add or remove is a replan that saves a new path version
  (diff with reason "you changed your gap"); a finished skill can't be removed (409), and an added
  one goes after the finished steps. An added skill is placed by the graph: a language starts in
  Tier 1 and needs nothing; anything else builds on its nearest graph parent in the plan (PHP →
  Laravel), or is ready at once when the user has that parent; a custom skill builds on its
  draft's prerequisites in the plan; only a skill with no parent goes after the plan's basics.
  Never hang an added skill under the goal's language just because it is first (the user saw
  PHP and Laravel under Kotlin). On a built path each add or remove is previewed first
  (`POST …/gap-previews`, no writes: what stays done, what changes, what comes next) and saved
  only when the user approves it.
- **AI on the current step** (Progress): with AI assistance on, the step content carries a longer
  `lesson` (sections) and fixed `explain` actions (through the home language, another example,
  common mistakes; never free text), answered by `POST …/skills/{skill_id}/explanations {kind}` and
  cached per step and kind. Off or failing: `lesson: null`, no actions, the labelled template
  note; the explain route answers 503 with a plain reason. There is no coach panel (removed:
  the user chose inline AI over proposals).
- **Where the app opens:** the session's `startPage`: Progress while the current goal has an
  unfinished path, else Profile (no path yet, goal finished), the wizard for nobody. The demo opens
  on Profile.
- **Level quiz:** the AI is normally on, so the level dialog opens on the AI quiz
  (`levelCheck.quiz {available, text}`), a wizard of five multiple-choice questions, each one
  level harder (level 1 basics … level 5 expert): `GET …/skills/{skill_id}/quizzes/{quiz_id}?attempt=n`
  (written once by the LLM, validated: five questions with levels 1–5 in order, 3–4 options,
  exactly one right, stored with its answers) and `POST …/quizzes/{quiz_id}/attempts {answers}`, scored by the API:
  one level per right answer, never below 1; the model never scores. The level can be saved at
  once; "Try again" is optional and unlimited (same questions in order, options moved). The API
  mixes the options on the first try too (models write the right one first); never show the stored order.
  "Decide later" keeps the current level. Only when the AI is unavailable (outage or switched
  off) does the dialog fall back to the user picking the level.
- **Skill years are derived when experience gives them:** a skill linked to roles or projects
  gets the years they cover together (overlaps counted once, e.g. 2019–2021 + 2021–now = 7);
  the API ignores years sent for it. Only a skill with no links keeps the years the user types.
- **The gap page is the requirement on one screen:** the API's `missing` list (learning order,
  "Lv 1 → 3", hours, where each comes from: the stack, the role, your project, added by you) with
  Remove on every row and "Add skill" on top; then a project's suggestions, the tree and the order.
- **Home stack is a chain from a language:** a language from the 16 rows of `STACK_TIERS.md`,
  optionally followed by a framework under it, and one under that ("Python", "Python / Django",
  "JavaScript / Node.js / Express"). Picking a framework picks its parents. Distance is measured
  from the root language only. The skill tree's left side has two columns: "Your language" and
  "Your frameworks & tools", each only when it has skills (no home stack: the tree starts at
  Tier 1); on a built path a step whose prerequisites are all done but whose turn has not come
  says "Waiting · step N", never "Locked"; every
  skill has a line from what it builds on: left skills from their nearest shown graph ancestor
  (JavaScript → TypeScript → Angular; one column: a bracket on the left edge), a step whose
  prerequisites the user already has from its nearest known graph ancestor when the graph has
  it (JavaScript → Node.js, solid: a real prerequisite), else from the plan's prerequisites it
  kept as `knownNeeds` (Composer → Laravel routing), a capstone with nothing left before it from
  the known skills; no line twice; empty columns (Tier 1 too) are left out; the language column and the `language` kind are exactly those 16
  rows (TypeScript, Kotlin, C# are languages), never a hand-picked list.
- **A language alone is a goal:** every stack goal is offered as the language on its own ("Rust":
  the language core, testing and a CLI capstone, no framework) followed by its language /
  framework goal ("Rust / Axum"). The framework can be added to the gap later. Goals are picked
  the same way as the home stack: one searchable list (`GET /api/v1/goal-stacks?home=`), each
  language followed by its frameworks one level in, every row with its description and skills.
  The home stack list (`GET /api/v1/home-stacks`) uses the same rich, nested rows.
  Both lists are the same chains (every STACK_TIERS row and the graph under it), minus the
  user's own language in the goal list. A chain with no hand-written plan gets one from the skill
  graph (language, tooling, its frameworks in order, testing, a capstone; no invented carry-over
  or links); its head start is the share of the plan's hours the user's skills already cover.
  The chosen home stack shows a card (`GET /api/v1/home-stacks/{stack_id}`) where each of its skills
  (Python, Django) gets years and a level 1–5, starting at the API's 1 year and level 3; they
  join the user's skills, and the step is not done until each has valid values.
- **Parents before children:** `seed/skill_kinds.json` is combined with `skills.json` (which stays
  untouched) when the graph is loaded. It names each home stack row's language, the platforms
  (SQL, Node.js, .NET, CSS, AWS…) and the groups (DevOps, QA, Design, AI…), plus parent links the
  graph has backwards (Android → Kotlin, .NET → C#). A parent that is a language or a platform is
  a `prerequisite` of its child (JavaScript → Node.js → Express); under a group it only sets the
  category. Adding a child to the profile also adds its missing ancestors: the skill search
  returns them (`parents`) and the add form asks years and a level for each (1 year, level 3 to
  start); adding a child to the gap puts its missing ancestors in first. The same in every skill search (role and
  project links too): a result shows its full chain, parents the user already has included
  (the API's `chain`: "JavaScript / TypeScript / Angular"), picking it links the parents
  first with the child nested under them, and the API stores the missing parents with the child. Removing a parent
  removes every skill that builds on it; the row carries the API's `removeWarning` and the UI asks
  first. Every parent in
  `skills.json` must be classified in `skill_kinds.json`.
  Chains follow `skills.json` as it is: TypeScript is under JavaScript there, so its chains read
  "JavaScript / TypeScript / Angular" (listed right after JavaScript's) and its plans start with
  JavaScript. TypeScript keeps its own STACK_TIERS row for distance. Never cut or mirror a graph
  link to make a language a root (the user asked for "JavaScript / TypeScript / Angular").
- **Skill order on Profile is the API's:** `GET /api/v1/users/{user_id}/skills?sort=recent|years|level` (Most recent:
  last year a role or project used it, path skills this year; Most years; Best known) sorts
  inside each group and returns the choices; React only shows them.
- **Quick-add follows the home stack:** "Common for <framework> developers" on Profile → Skills
  comes from the home stack's part of the graph (its skills, their parents, what builds on each,
  then common tools), never a fixed list. `minor` skills in `skill_kinds.json` (JSON, jQuery) are
  never suggested or offered as a home stack.
- **Home stack offer:** when a path is finished and the profile has no home stack, Progress
  offers the finished stack as home stack (`homeStackOffer` in the progress view,
  `PATCH /api/v1/users/{user_id}` with `homeStack`); never set it without the user's click. The offer lives on
  Progress only (not Path); the home stack is changed any time from the chip next to the name on
  Profile (stacks from `GET /api/v1/home-stacks`).
- **Never learn twice:** every plan leaves out skills the user already has: profile skills and
  every skill of another finished path (PHP finished, then PHP / Laravel starts at Laravel). They
  show in the tree as "Already learned" and their hours add to the head start.
- **Path timeline:** the path view's `timeline` is one line, root first: the known skills the
  steps build on (profile skills and skills learned on another path, back to the root language),
  then every step in order (done, current, locked) and the capstone as the goal. Its steps are
  exactly the path's steps; Path hides a tier with no steps.
- **A finished goal steps aside:** when the last step is done the goal is no longer active
  (`GET /api/v1/users/{user_id}/goals`, active or finished): the Gap, Path and Progress tabs hide, and those pages show what
  was finished, where it was saved and "Choose your next goal". Profile's goal card offers the same. Progress hides its "Change goal" card then (`canChangeGoal: false`).
- **Stacks learned:** finishing a stack goal's path lists the stack under Experience → "Stacks
  learned" (derived, never typed in; kept while it grows). It shows when it was finished (date and time); the
  next stack is added with "+ Add new stack" at the group's top right, which opens the goal picker
  on "New stack" (no "Learn a skill" on a learned stack).
- **Experience roles:** the job title is picked from the API's list (`GET /api/v1/job-titles`;
  anything else is a 422); the company is optional. Job titles are general names only
  ("Backend Engineer", never "Backend Engineer, Go", "Python Developer" or any language or
  stack in the title); the stack shows through the linked skills.
  Never put stack-specific roles ("Backend engineer, Elixir") in that list (the user rejected it).
- **Role goals are a general role plus a stack:** the role comes from the same general titles
  (`GET /api/v1/goal-roles`), the stack from the goal stack list (a language, or a framework under
  it); "Backend Engineer" + Django is the role goal "Backend Engineer · Python / Django" on that
  stack's graph. There are no fixed stack-specific roles.
- **Each role adds its own skills:** `seed/role_skills.json` gives every job title 2–5 graph
  skills (reason, hours, exercise, link). A role goal's plan is the stack's plan plus those, so a
  backend and a frontend engineer on one stack get different gaps. They enter the gap directly and
  can be removed; parents come first, a group ("DevOps") is never a step, and a skill the user has
  covers what it builds on (PostgreSQL covers SQL). Derived from the seed, never stored.
- **A project suggests its own skills:** saving a new project goal (or a first one in onboarding)
  makes one AI call for up to five graph skills its description needs next to the stack; AI off or
  failing: skills the description names, then `seed/project_keywords.json`, labelled `fallback`.
  They are stored with the goal as `suggested` gap items and shown as the gap's `review`; approving
  adds the skill with its reason, rejecting an approved one is a replan. A project chosen again
  keeps its reviewed list and asks nothing.
- **Routes:** the contract is `backend/ROUTES.md` (56 routes); change a route there first.
- **REST paths follow one pattern:** `/api/v1/<entities>/{<entity>_id}/<entities>/{<entity>_id}…`:
  every resource segment plural, kebab-case for two words (`checklist-items`), each id named
  after its entity in the singular (`{user_id}`, `{skill_id}`), no singular segments. An id may use
  the last word of a dashed segment when it is the same entity (`checklist-items/{item_id}`,
  `home-stacks/{stack_id}`). Every layer names a route's file `<parent>_<entity>` after the nearest id in
  its path, the user included (`…/users/{user_id}/goals` → `user_goal.rs`, `…/goal-previews` →
  `user_goal_preview.rs`, `/v1/goal-stacks` → `goal_stack.rs`): handlers, DTOs, services,
  repositories, tables and tests use that same name (backend/CLAUDE.md "Naming across layers"). An id after a collection is always that collection's
  own id; a resource that belongs to another entity nests under it
  (`…/paths/{path_id}/progress-reports`, never `…/progress-reports/{path_id}`). Everything
  about a skill the user learns hangs under that skill: `/api/v1/users/{user_id}/skills/{skill_id}/contents`,
  `…/quizzes`, `…/checklist-items`, `…/explanations`. Never `/path/steps/…` or `/progress-steps/…`
  (the user rejected both). PUT, PATCH and DELETE always end in the entity's own id
  (`PATCH …/gap-items/{item_id}`), never on a collection; only GET and POST address a collection.
  `/api` is the one general prefix, mounted once; the version is part of every route's own path
  (`/v1/users/{user_id}/…` in Rust and in each `api.ts` call), so one route can move to `v2` alone. Exception: `GET /api/health` has no version (infrastructure, never changes).
- **Dropdown options are paged:** every list a dropdown shows has an endpoint taking `q`, `cursor`
  and `limit` (1–50) that searches and returns `{ items, nextCursor, total }`.
- **A finished goal joins the profile:** skills finished on a path show on Profile → Skills
  (level as the user set it). When the last step of a role or project path is done, the goal is
  added once to Experience → Projects for this year, linked to the path's skills (a role goal is
  stored as a project, not a job, so it adds no work years).
- **Gamification is derived, never stored:** XP = 10 per study hour, head start % = share of the
  goal covered by carry-over, badges computed from progress. No extra tables. A badge on Profile opens
  its path's badges (`GET /api/v1/users/{user_id}/paths/{path_id}/badges`) in a dialog, listed as on Progress.
- **Study plan:** the user sets hours a day and study days (the `study-hours` and `study-days`
  settings, `PATCH /api/v1/users/{user_id}/settings/{setting_id}`); the API returns the finish date and uses the plan's hours a week for the
  week plan and every "about N weeks". Behind is derived, never tracked per day: study days since
  the plan started × hours a day, minus the hours done since (finished steps plus the current
  step's ticked exercise share). A whole missed day shows in the header bell with the new finish
  date; "Recalculate" (`POST …/schedule-restarts`) starts the plan again from today. A new
  path version or goal starts it again too. To show it on
  Ana, run `scripts/demo-missed-day.sh`.
- **Resources** are curated links in the seed (`stack_plans.json`, `role_skills.json`): video, docs or
  guide. Never embed players; the LLM never picks or writes a link.

## LLM rules

- Services call only the `ports::llm::LlmClient` trait. Inside `llm/`, providers implement
  `Provider`: `OpenAiCompatibleProvider` (real), `FakeProvider`, `FailingProvider`, selected by
  `LLM_PROVIDER`; `ResilientLlm` wraps the chosen one and is the only `LlmClient` (D19).
- Every client is wrapped in `llm::resilient::ResilientLlm`: at most 4 concurrent calls (5 s max
  wait for a slot), 10 s per attempt, one retry on timeout / 5xx / malformed output, and JSON
  extracted from markdown fences or surrounding prose. Worst case 25 s, under the 30 s request
  timeout, so a slow provider ends in a labelled fallback, not a 408.
- At most one LLM call per HTTP request; anything longer is generated once and cached.
- **Two-level validation:** `llm/` accepts only a reply with JSON; services and domain check its shape
  and business correctness (skills exist in the graph, lengths, no duplicates).
- **AI assistance switch** (the header chip's menu): the user's `ai-assistance` setting
  (`PATCH /api/v1/users/{user_id}/settings/{setting_id}`). Off makes every LLM call for that user fail as in an outage, so each AI spot shows its labelled
  fallback and the chip says "AI off". It is how the demo shows what the LLM adds and that it
  fails gracefully. In Rust: the service reads the setting and goes straight to the fallback when it is off;
  `GET /api/health` reports only whether a provider is configured.
- On failure, the service uses fixed data from the seed (the plan's step template, word matches in
  the skill graph) and labels the result `template` or `fallback`. Nothing in the core waits on the LLM.
- Provider- and model-agnostic: OpenAI-compatible API via `LLM_BASE_URL`, `LLM_MODEL`,
  `LLM_API_KEY` (works with Claude at `https://api.anthropic.com/v1/`). Don't send
  `response_format`: Claude's compatible endpoint rejects `json_object`. A request's `max_tokens`
  is the answer's size; `openai.rs` adds room for thinking, which counts toward it. Never log keys, headers
  or full prompts.

## Security

No accounts or passwords (a deliberate scope cut). A profile belongs to its browser (D23), and
everything else is built safely:

- **Who may do what:** a browser holds a random key in an `HttpOnly`, `SameSite=Strict` cookie; the
  database stores only its hash (`sessions`). Every `/users/{user_id}/…` handler takes `UserParam`,
  which lets the request pass only when the browser is signed in as that user: 401 when signed out,
  404 for anyone else's id. Never read a user's id any other way (not from a body or query). A
  browser sees and signs in to its own profiles only; the demo user is shared and reset on sign-in.
- **Every other id belongs to someone:** a query by role, project, goal, path, gap item or draft id
  also filters by the user, or the id was just read from the user's own rows. Custom skills are private: read the graph with
  `SkillRepository::graph(Some(user))`; `None` only where no user exists. AI text cached per
  skill is shared, so its prompt never holds anything a user typed or text written from it.

- **Input:** validate every request DTO in the service before use: lengths (names ≤ 80 chars,
  descriptions ≤ 2 000), ranges (level 1–5, years 0–60), known enums. Reject with 422, never panic.
- **SQL:** only bound parameters (`.bind(…)`). Never build SQL with `format!`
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
  the repository checks it under the lock. If another version was saved meanwhile, return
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
- Every write transaction starts with `SET LOCAL lock_timeout = '5s'` and
  `SET LOCAL statement_timeout = '10s'`. A lock timeout (`55P03`) and a unique violation (`23505`)
  map to `RepoError::Conflict` (409); the UI reloads and says why.
- Gap add / remove follow the same lock order.

## Demo data (one source for the demo, fixtures and tests)

Ana, home stack Python / Django. Skills (level, years): Python 4 (6), Django 4 (5), PostgreSQL 3 (5),
Docker 3 (3), Git 4 (6). Jobs: Software Engineer at DataNest
(2020–2021), Backend Engineer at Shopwave (2021–now) with the project Order management API; their
years are the skills' years. She rated Elixir syntax 2 and Mix & Hex 3. Goal: new stack Elixir / Phoenix (far). Path version 2: Elixir syntax and
Mix & Hex done, Ecto in progress; v1 → v2 when she added ExUnit to the gap.
Nothing is scripted: signing in to the demo resets her and runs the real use cases.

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
scripts/sqlx-prepare.sh                         # after changing a query or a migration; commit .sqlx/
cd backend && cargo llvm-cov --all-targets --fail-under-lines 100 --fail-under-functions 100
                                                # coverage; needs `docker compose up -d db`; with
                                                # Homebrew Rust set LLVM_COV and LLVM_PROFDATA to
                                                # $(brew --prefix llvm)/bin/llvm-cov and llvm-profdata
cd frontend && npm run dev                      # Vite on :5173, proxies /api to the Rust API on :8080
cd frontend && npm run lint && npm run typecheck
cd backend && cargo audit && cd ../frontend && npm audit --audit-level=high   # before submitting
```

## Before you say a task is done

- Backend: `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass, and
  `cargo llvm-cov --all-targets --fail-under-lines 100 --fail-under-functions 100` passes: every
  line and function is covered, edge cases included (backend/CLAUDE.md "Tests and coverage").
- Frontend: `npm run lint` and `npm run typecheck` pass.
- For non-trivial changes, run the `reviewer` agent on the diff.
- After a frontend feature, and before recording the demo, run the `ui-reviewer` agent on the
  running app (it uses the Playwright browser from `.mcp.json`).

## Learned rules

Corrections from the user, captured so they never need repeating. Newest last. One line each:
the rule, then why, in a few words. Move a rule into the owning `CLAUDE.md` or skill when one fits.

- The design PDFs are the user's own design, open to change; the binding requirements are the
  challenge's five capabilities (`CHALLENGE.md`). Never argue against a proposed change because
  "the PDF shows it differently" — judge it against the challenge. (User designed the PDF.)
- A refactor keeps every rule in this file, the `CLAUDE.md` files and the decision log, names and
  layers included. If one is in the way, stop before changing code: name the rule, say why it should
  change and what that gains, and wait for the user's yes. (A size cut broke agreed rules unasked.)

<!-- - Example: Use `{param}` route syntax, never `:param` (Axum 0.8; user correction, day 1). -->

