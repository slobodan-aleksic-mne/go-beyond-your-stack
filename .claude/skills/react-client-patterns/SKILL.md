---
name: react-client-patterns
description: Reference patterns for the React client in frontend/ — feature folders, api functions, TanStack Query hooks, mutations, pages with loading and error states, source badges, and pointing the client at the mock json-server or the real API. Use whenever writing or changing code in frontend/src.
---

# React client patterns

**Examples, not rules.** This skill shows how frontend code is shaped here, using this project's
names. Copy the shapes; adapt names and fields.

**Rules live in one place only:** `frontend/CLAUDE.md` (structure, display-only rule, libraries,
file size, security) and `AGENTS.md`. If an example here seems to disagree with them, the rules win.

**Real code wins.** Once a real file exists for a pattern in `frontend/src/`, it is the reference,
not the example below. After the first real implementation, replace that section's example with a
pointer to the file (e.g. "see `src/features/learning-path/api.ts`") and commit it as `Learn: …`.

## 1. Folder roles (example tree)

```
src/
  main.tsx               QueryClientProvider, RouterProvider, Toaster
  api/
    client.ts            request<T>() + ApiError
    keys.ts              query key factory
    generated/           ts-rs output (never edit)
  types/                 handwritten types, one file per entity + index.ts
  features/
    onboarding/          api.ts  components/Wizard.tsx StepSkills.tsx StepGoal.tsx
    profile/             api.ts  components/GoalCard.tsx ChangeGoalDialog.tsx
    skills/              api.ts  components/SkillSearch.tsx SkillTable.tsx
    gap-analysis/        api.ts  components/SkillTree.tsx GapCard.tsx AddSkillPanel.tsx
    learning-path/       api.ts  components/StepCard.tsx TransferNote.tsx
    progress/            api.ts  components/NextStepCard.tsx LevelDialog.tsx VersionDiff.tsx
    coach/               api.ts  components/CoachPanel.tsx ProposalDiff.tsx
  pages/                 OnboardingPage.tsx ProfilePage.tsx GapPage.tsx PathPage.tsx ProgressPage.tsx
  layouts/               AppLayout.tsx (nav + AiStatusChip opening CoachPanel)
  components/            ui/ (shadcn) + shared: SourceBadge.tsx AiStatusChip.tsx FallbackBanner.tsx
  hooks/                 useCurrentUser.ts
  lib/                   utils.ts (cn), format.ts (display only)
```

```ts
// src/types/skill.ts — an entity's variants together, sharing fields like the Rust structs
export type SkillSource = "graph" | "custom" | "ai";
export type SkillCreate = { name: string; parentId: string | null };
export type Skill = SkillCreate & { id: string; source: SkillSource };
export type SkillUpdate = Partial<SkillCreate>;
```

Placement, file-size and library rules live in `frontend/CLAUDE.md`.

## 2. Query keys (one place)

```ts
// src/api/keys.ts (shared by all features)
export const keys = {
  profile: (userId: string) => ["profile", userId] as const,
  gap: (userId: string) => ["gap", userId] as const,
  path: (userId: string) => ["path", userId] as const,
  progress: (userId: string) => ["progress", userId] as const,
  coach: (userId: string) => ["coach", userId] as const,
  health: ["health"] as const,
};
```

## 3. API function — the real REST path from day one

`api.ts` only calls `request()` / `command()` with the path the Rust handler will have. Until
Rust runs, `npm run dev` starts the temporary json-server in `frontend/mock-api/` (D12) and Vite
proxies `/api` to it; the mock endpoint goes in `mock-api/<feature>/routes.ts` at the same path. Paths come from
`backend/ROUTES.md`; `userUrl(id, p)` builds `/v1/users/{id}{p}`:

```ts
// frontend/mock-api/learning-path/routes.ts (temporary; the rule itself lives in Rust)
export const pathRoutes = [route("get", "/v1/users/:id/paths/:pathId", () => fetchPath())];
```

The client function never changes when Rust replaces the mock:

```ts
import { command, request, send, userUrl } from "@/api/client";

export const getPath = (userId: string, pathId: string) =>
  request<PathView>(userUrl(userId, `/paths/${encodeURIComponent(pathId)}`));

export const markStepDone = (userId: string, skillId: string) =>
  command(userUrl(userId, `/skills/${encodeURIComponent(skillId)}/completions`), send("POST"));
```

## 4. One fetch helper

```ts
// src/api/client.ts
export class ApiError extends Error {
  constructor(public status: number, message: string) {
    super(message);
  }
}

export async function request<T>(url: string, init?: RequestInit): Promise<T> {
  const res = await fetch(url, {
    ...init,
    headers: { "Content-Type": "application/json", ...init?.headers },
  });
  if (!res.ok) {
    const body = await res.json().catch(() => ({ error: res.statusText }));
    throw new ApiError(res.status, body.error ?? res.statusText);
  }
  return res.json() as Promise<T>;
}
```

## 5. Query and mutation hooks (next to the functions)

```ts
// src/features/learning-path/api.ts (continued)
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { keys } from "@/api/keys";

export function usePath(userId: string) {
  return useQuery({ queryKey: keys.path(userId), queryFn: () => getPath(userId) });
}

export function useMarkStepDone(userId: string) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (skillId: string) => markStepDone(userId, skillId),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: keys.path(userId) });
      qc.invalidateQueries({ queryKey: keys.gap(userId) });
    },
  });
}
```

Rules: no `setQueryData` tricks that recompute domain data; invalidate and let the API answer.

## 6. Feature component and thin page

```tsx
// src/features/learning-path/components/LearningPath.tsx
import { usePath } from "../api";
import { StepCard } from "./StepCard";
import { DiffBanner } from "./DiffBanner";
import { Skeleton } from "@/components/ui/skeleton";
import { Alert, AlertDescription } from "@/components/ui/alert";

export function LearningPath({ userId }: { userId: string }) {
  const { data, isPending, error } = usePath(userId);

  if (isPending) return <Skeleton className="h-64 w-full" />;
  if (error) {
    return (
      <Alert variant="destructive">
        <AlertDescription>Could not load the learning path: {error.message}</AlertDescription>
      </Alert>
    );
  }

  return (
    <section className="space-y-4">
      {data.lastDiff && <DiffBanner diff={data.lastDiff} />}
      {data.steps.map((step) => (
        <StepCard key={step.skillId} step={step} isNext={step.skillId === data.nextSkillId} />
      ))}
    </section>
  );
}
```

```tsx
// src/pages/PathPage.tsx — composes features, nothing else
import { LearningPath } from "@/features/learning-path/components/LearningPath";
import { useCurrentUser } from "@/hooks/useCurrentUser";

export function PathPage() {
  const userId = useCurrentUser();
  return <LearningPath userId={userId} />;
}
```

Note what the component does **not** do: it doesn't sort steps, decide which one is next, or work
out blocked steps. `steps` arrive ordered; `nextSkillId`, `blocked` and `waitingOn` come from the data.

## 7. Small typed components

```tsx
// src/components/SourceBadge.tsx
import { Badge } from "@/components/ui/badge";
import type { ContentSource } from "@/types";

const label: Record<ContentSource, string> = {
  ai: "AI",
  fallback: "Fallback",
  template: "Template",
};

export function SourceBadge({ source }: { source: ContentSource }) {
  return <Badge variant={source === "ai" ? "default" : "secondary"}>{label[source]}</Badge>;
}
```

Mapping a value to a label or icon is presentation, not business logic.

## 8. Dialog for "update your level?"

The dialog collects the user's choice and calls a mutation. It never computes a level.

```tsx
const update = useUpdateSkillLevel(userId);
// ...
<Button onClick={() => update.mutate({ skillId, level: chosenLevel })} disabled={update.isPending}>
  Save level
</Button>
```

## 9. Swapping a mock for the real API

1. The backend endpoint exists at the path `mock-api/` used, and ts-rs has generated its types in
   `src/api/generated/`.
2. Change the type import from `@/types` to `@/api/generated/...`.
3. Run `npm run dev:api` (proxy to Rust) and check the page. `api.ts` needs no change.
4. Delete the route from `mock-api/`; once every route is in Rust, delete `mock-api/` and the
   temporary dev dependencies (D12).
5. `npm run typecheck` — fix every mismatch it reports in the pages, never by casting.

## Before finishing

Follow `frontend/CLAUDE.md` → "Before you say a task is done". The `reviewer` agent checks the
rules; the `ui-reviewer` agent checks the result in a browser.
