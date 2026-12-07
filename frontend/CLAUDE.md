# frontend/ — React rules

Visual reference: `docs/Go-Beyond-Your-Stack-Design-Review-v3.pdf`. Match its layout, tokens and
copy; build with the components and rules below. Port the design tokens (colours, type scale,
radii, spacing) into the Tailwind theme once and use token names, never raw hex values. Fonts:
`@fontsource/inter` and `@fontsource/source-code-pro`. Icons: `lucide-react`.

This is a **display-only client**. The organizers require the five core capabilities to be
implemented in Rust, so React must not contain business logic.

## Structure

```
src/
  main.tsx              QueryClientProvider, router, Toaster
  api/
    client.ts           request<T>(), command(), userUrl(), send(), query() + ApiError — the one
                        fetch helper
    useJourneyPost.ts   bodyless POST that refreshes every journey query
    cvForm.ts           the CV upload as multipart FormData
    demoSwitches.ts     dev only: posts ?llm= / ?conflict= / ?fail= / ?missed= to the mock API
    useGoals.ts useSettings.ts progressReport.ts stepContent.ts   shared queries (goals and
                        the active path id, settings, progress report, step content)
    keys.ts             query key factory
    generated/          ts-rs output; never edit by hand
  types/                handwritten types, one file per entity + index.ts (replaced by generated/)
  features/
    onboarding/         api.ts, components/ (Wizard, StepName, StepHomeStack,
                        StepSkills, StepGoal, FirstVisitCard with "Sign in as …",
                        SignOutButton in the header; no accounts, sign-out keeps the profile)
    profile/            api.ts, components/ (ProfileHeader, GoalCard)
    skills/             api.ts, components/ (SkillsPanel, SkillRow, LevelSteps,
                        NewSkillForm: years and level before a skill is added)
    experience/         api.ts, components/ (ExperienceCard, RoleDialog and
                        ProjectDialog for add and edit, ProfileCvImport)
    gap-analysis/       api.ts, components/ (QuestHeader, SkillTree, GapCard,
                        AddSkillPanel, SuggestionList for role and project goals)
    learning-path/      api.ts, components/ (PathSummary, StepCard, StepBody): the map,
                        read-only
    progress/           api.ts, components/ (PathChangedBanner, DoneBanner, NextStepCard,
                        ExerciseChecklist, MarkDoneButton, LevelDialog, VersionDiff,
                        TransferCoachCard: the current step's transfer note with the
                        home-language ↔ new-language code, StepLesson and ExplainMore with
                        the AI on, LevelQuiz in the level dialog): the cockpit, where steps
                        are ticked and marked done
    ai/                 api.ts, components/ (AiMenu: the header chip's menu with AiSwitch)
    schedule/           api.ts, components/ (StudyPlanCard on Path, ScheduleBell in the header,
                        BehindNotice): hours a day, study days, finish date, missed days
  pages/                OnboardingPage, ProfilePage, GapPage, PathPage, ProgressPage — compose
                        features only
  layouts/              AppLayout (navigation + AiMenu)
  components/           ui/ (shadcn primitives) + shared by 2+ features (SourceBadge,
                        AiStatusChip, FallbackBanner, TransferNote, CodeCompare, ResourceLinks, change-goal/ (ChangeGoalDialog:
                        pick → review the dry run → approve; used by Profile and Progress), LevelPicker, EmptyState, GoalPicker, SearchSelect,
                        cv/ for the CV import dialog used by onboarding and profile)
  hooks/                shared non-data hooks (useCurrentUser)
  lib/                  utils.ts (cn) and format.ts — display formatting only
```

Rules:
- Each feature's `api.ts` holds its TanStack Query hooks, and they only call `request()` /
  `command()` with the real REST paths. Nothing in `src/` imports `mock-api/` or mock JSON.
- Until the Rust API runs, `npm run dev` starts the json-server mock API and Vite proxies `/api`
  to it; `npm run dev:api` proxies to Rust on :8080. A new endpoint gets its route in
  `mock-api/<feature>/routes.ts` with the same path the Rust handler will have.
- Pages compose features and contain no logic. Feature components display data from their own
  `api.ts` hooks.
- A feature never imports another feature's internals. Anything two features need moves to
  `components/`, `hooks/` or `types/`.
- `mock-api/` is deleted once the Rust API serves every route; handwritten `types/` are replaced by
  `api/generated/`.
- `lib/` formats values for display only. A helper that looks at levels, statuses or effort to
  **decide** something belongs in the API.
- A component used by one feature lives in that feature's `components/`; when a second feature
  needs it, move it to `components/`.

Code shapes (examples): the `react-client-patterns` skill.

## Libraries

- Runtime: `react`, `react-dom`, `react-router`, `@tanstack/react-query`, `tailwindcss` +
  `@tailwindcss/vite`, shadcn/ui (brings `radix-ui`, `class-variance-authority`, `clsx`,
  `tailwind-merge`, `lucide-react`), `sonner` for toasts.
- Logos: `simple-icons` (D13), drawn only by `components/StackLogo.tsx`; the API names the slug.
- Dev: `typescript`, `vite`, `@vitejs/plugin-react`, `eslint`, `typescript-eslint`,
  `eslint-plugin-react-hooks`, `prettier`, `prettier-plugin-tailwindcss`,
  `@tanstack/react-query-devtools`.
- Fonts: self-hosted `@fontsource/*` packages only. The backend's Content-Security-Policy blocks
  external fonts, CDNs and Google Fonts `<link>` tags, so they would work in `npm run dev` but break
  in the Docker build.
- Temporary dev-only (D12, removed with `mock-api/`): `json-server@0.17`, `tsx`, `@types/node`,
  `@types/json-server`.
- Do not add: zustand, redux, axios, msw, date libraries, form libraries. Ask first if
  something seems to need a new dependency, and log it in the decision log.

## File size and splitting

- Files stay at 100–150 lines. When a component grows past that, extract
  sub-components into the same feature's `components/` folder.
- Types live in `src/types/`, one file per entity (`skill.ts`, `goal.ts`) with an `index.ts`
  re-exporting them. A feature's `api.ts` splits into `api/` files per entity if it grows.
- Per entity, keep its variants together: `Skill`, `SkillCreate`, `SkillUpdate`. Share fields
  with intersection types (`type Skill = SkillCreate & { id: string; source: SkillSource }`),
  mirroring the Rust structs.

## Rules

- **No business logic.** No sorting, filtering, grouping, effort maths, status rules or fallback
  decisions on domain data. If a page needs it, it belongs in the API (in `mock-api/` until
  the Rust handler exists). Pure presentation (formatting a date, choosing an icon for a status) is fine.
- Never import `mock-api/` or mock JSON from `src/`.
- Server state lives in TanStack Query. Mutations invalidate the queries they affect.
  No Zustand, Redux or global stores; local UI state uses `useState`.
- TypeScript strict mode. No `any`. Props typed explicitly.
- Function components only; one component per file; named exports.
- Use shadcn/ui primitives (Card, Badge, Button, Dialog, Table, Tabs) before writing custom UI.
- Every request shows loading and error states (see "Common states" in the design PDF). An AI
  result shows a source badge ("Generated by AI", "From skill graph", "Template") from the API's
  `source` field. When the AI fails, show the `FallbackBanner` (message + Retry) in place; never a
  separate error page.
- One primary action per card or screen (e.g. "Start this step", "Continue my path"); secondary
  actions are outline buttons or links.
- The first visit (no profile) opens the onboarding wizard; afterwards the app opens on Profile.
- Badges, XP, head start, lock states, the tree layout (column and row per node) and the next step
  all come from the API. The client never computes them.
- Anything a finished learning path gave the user (skill rows, linked skill chips, experience items)
  shows the API's `LearnedBadge` as the green `components/LearnedBadgeView`, with its hint as the
  hover title; never a one-off green pill or a "from finished steps" line.
- Every dropdown is a `components/SearchSelect`, never the plain shadcn `Select`: searchable, a
  virtual list (only rows in view are rendered) and paged on scroll. Its options come from a paged
  API endpoint (`GET …?q=&cursor=&limit=` → `OptionPage`, read with `useOptionPages`); the API
  searches, React never filters options. Goal stacks use compact rows like the skill search
  (chain on the left, "Framework · 69% head start" hint on the right; the chosen stack's card
  shows the rest). Only `rich` rows show description and detail lines and indent by `depth`.
- There is one dropdown: `SearchSelect`. Each place switches its features on with props (a paged
  `url` or a caller's `source`, `rich`, `searchTrigger`); never write a second dropdown. Skill
  searches use `SkillSearchBox`, a thin wrapper that feeds it the API's skill search, and every
  skill search in `mock-api/` goes through `core/skillSearch.ts` (same graph, chain and custom row).
- An optional single choice is cleared by clicking the selected item again; never add a "None" or
  "I'm new" option for it (the user asked for untoggle, not an extra choice).
- Mock views show the signed-in user's own data: "Your stack", carry-over, head start and
  "partly known" come from their profile, never from Ana's demo snapshots (an empty profile
  shows an empty stack, not Python / Django).
- Role and project gaps keep their approval list below the skill tree, as it is now. The user
  tried "review list first, then a summary line" and rejected it; don't propose it again.
- "Add skill to gap" shows only a few suggestions (graph plans: up to four right under the
  stack); typed text searches the whole graph like every skill search ("dja" finds
  "Python / Django"). Never list the whole graph as suggestions.
- Progress is where a step is learned (full transfer coach with code, resources, exercise, Mark
  as done). Path is the overview: order, tiers, hours, the week plan, and per step (locked ones
  too) why here, a one-line transfer hint (the API's `transfer.hint`) and the resources; never
  the full note or the exercise. Backups in `.design-backup/` (before-learn-on-progress,
  before-path-hints).
- Before a visual change, save `.design-backup/before-<change>.tgz`; once the user has had a
  change undone, delete its backup (it has served its purpose).
- Keep it clean and functional. No animations until all five capabilities work end to end.
- "Make it more beautiful" means restyle that one screen inside the current theme (tokens, pills,
  violet): same content, copy and sections, no new headers, labels or panels, and no change to
  shared components other screens use. If the direction is unclear, ask first. (User undid a
  redesign that added a from → to header and changed the shared change columns.)
- The app header keeps the product's own mark (`BrandMark`: a stack of blocks whose violet top block steps out, "Go beyond your stack").
  Never put the Proxify or Proxify Hackathons logo in the app; credit the event in the README
  and the demo video, and never imitate their mark. Change the mark only when the user asks. (The user
  undid a Proxify wordmark, then asked for this stacked-blocks mark.)
- A row too long for its box (Path's timeline) scrolls sideways inside the box: fixed-width
  points, page grids `grid-cols-[minmax(0,1fr)]` (and `lg:grid-cols-[minmax(0,1fr)_19rem]`),
  never a page wider than the window (checked at 320, 375 and 768 px). Fix overflow with
  scrolling, never by dropping points: the timeline keeps the known skills before the steps,
  carry-over ones (Python before Rust) included. (The user undid hiding them.)
- Build only the screens and flows in the two PDFs. There is no History page: version diffs live
  in the Progress screen ("When the path changes"). Don't keep or invent UI the PDFs don't show.

## Security

- Render all API text, especially AI-generated content, as plain text. Never use
  `dangerouslySetInnerHTML`.
- No secrets in the frontend: every `VITE_*` variable ends up in the public bundle.
- On `409 Conflict` (the path changed elsewhere), invalidate the path query and show
  "Your path was updated — showing the latest version" instead of retrying blindly.
- Validation messages come from the API's 422 response; client-side checks are only for UX.

## Before you say a task is done

`npm run lint` and `npm run typecheck` pass, and nothing in `src/` imports `mock-api/`.
