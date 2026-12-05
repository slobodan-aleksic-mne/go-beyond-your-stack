# frontend/ — React rules

This is a **display-only client**. The organizers require the five core capabilities to be
implemented in Rust, so React must not contain business logic.

## Structure

```
src/
  main.tsx              QueryClientProvider, router, Toaster
  api/
    client.ts           request<T>() + ApiError — the one fetch helper
    keys.ts             query key factory
    generated/          ts-rs output; never edit by hand
  types/                handwritten types, one file per entity + index.ts (replaced by generated/)
  features/
    profile/            api.ts, mocks/, components/ (ProfileForm, GoalForm)
    skills/             api.ts, mocks/, components/ (SkillSearch, AddCustomSkill, SkillTable)
    gap-analysis/       api.ts, mocks/, components/ (GapList, SuggestionRow)
    learning-path/      api.ts, mocks/, components/ (StepCard, DiffBanner, LevelDialog,
                        HistoryList) — includes marking steps done and "what's next"
  pages/                ProfilePage, GapPage, PathPage, HistoryPage — compose features only
  layouts/              AppLayout (navigation + ProviderStrip)
  components/           ui/ (shadcn primitives) + components shared by 2+ features (SourceBadge)
  hooks/                shared non-data hooks (useCurrentUser)
  lib/                  utils.ts (cn) and format.ts — display formatting only
```

Rules:
- Each feature's `api.ts` holds its api functions and TanStack Query hooks, and is the **only**
  file that reads that feature's `mocks/`. Later it calls `request()` instead.
- Pages compose features and contain no logic. Feature components display data from their own
  `api.ts` hooks.
- A feature never imports another feature's internals. Anything two features need moves to
  `components/`, `hooks/` or `types/`.
- Mocks are deleted once the feature uses the real API; handwritten `types/` are replaced by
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
- Dev: `typescript`, `vite`, `@vitejs/plugin-react`, `eslint`, `typescript-eslint`,
  `eslint-plugin-react-hooks`, `prettier`, `prettier-plugin-tailwindcss`,
  `@tanstack/react-query-devtools`.
- Fonts: self-hosted `@fontsource/*` packages only. The backend's Content-Security-Policy blocks
  external fonts, CDNs and Google Fonts `<link>` tags, so they would work in `npm run dev` but break
  in the Docker build.
- Do not add: zustand, redux, axios, msw, json-server, date libraries, form libraries. Ask first if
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
  decisions on domain data. If a page needs it, it belongs in the mock JSON now and in the API
  later. Pure presentation (formatting a date, choosing an icon for a status) is fine.
- Never import mock JSON outside the owning feature's `api.ts`.
- Server state lives in TanStack Query. Mutations invalidate the queries they affect.
  No Zustand, Redux or global stores; local UI state uses `useState`.
- TypeScript strict mode. No `any`. Props typed explicitly.
- Function components only; one component per file; named exports.
- Use shadcn/ui primitives (Card, Badge, Button, Dialog, Table, Tabs) before writing custom UI.
- Every request shows loading and error states. An AI result shows a source badge
  ("AI" or "Fallback") from the API's `source` field.
- Keep it clean and functional. No animations until all five capabilities work end to end.

## Security

- Render all API text, especially AI-generated content, as plain text. Never use
  `dangerouslySetInnerHTML`.
- No secrets in the frontend: every `VITE_*` variable ends up in the public bundle.
- On `409 Conflict` (the path changed elsewhere), invalidate the path query and show
  "Your path was updated — showing the latest version" instead of retrying blindly.
- Validation messages come from the API's 422 response; client-side checks are only for UX.

## Before you say a task is done

`npm run lint` and `npm run typecheck` pass, and no file except a feature's `api.ts` imports mocks.
