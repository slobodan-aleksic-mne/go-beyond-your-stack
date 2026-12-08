---
name: react-client-patterns
description: Reference patterns for the React client in frontend/ — feature folders, api functions, TanStack Query hooks, mutations, pages with loading and error states, source badges and dropdowns. Use whenever writing or changing code in frontend/src.
---

# React client patterns

**The real code is the reference.** This skill says which file to copy for each pattern. Rules live
in `frontend/CLAUDE.md` (structure, display-only rule, libraries, file size, security) and
`AGENTS.md`; if something here seems to disagree with them, the rules win.

## Where each pattern lives (`frontend/src/`)

| Pattern | Copy from |
|---|---|
| Fetch helper, `ApiError`, `userUrl()`, `send()`, `query()` | `api/client.ts` |
| Query keys, and `journeyKeys` (all a path change touches) | `api/keys.ts` |
| A read hook | `features/learning-path/api.ts` (`usePath`) |
| Write hooks that refresh the journey | `features/skills/api.ts` (`useSkillWrite`) |
| A query two features need | `api/useGoals.ts`, `api/stepContent.ts` |
| A thin page | `pages/GapPage.tsx` |
| Loading, empty and error states | `features/learning-path/components/LearningPath.tsx` |
| A label from the API's `source` | `components/SourceBadge.tsx` |
| A dialog with a form and 422 messages | `features/experience/components/RoleDialog.tsx` |
| Every dropdown | `components/SearchSelect.tsx`, paged by `api/useOptionPages.ts` |
| The signed-in user | `hooks/usePageUser.ts` |
| Types, one file per entity | `types/` |

## The usual shape

```ts
/** GET /api/v1/users/{user_id}/…: what it returns, in one line. */
export const useThing = (userId: string) =>
  useQuery({
    queryKey: keys.thing(userId),
    queryFn: () => request<Thing>(userUrl(userId, "/things")),
  });

export function useAddThing(userId: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (t: ThingCreate) => request<Thing>(userUrl(userId, "/things"), send("POST", t)),
    onSuccess: () => {
      journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey }));
    },
  });
}
```

- Paths come from `backend/ROUTES.md`, shapes from `backend/DTOS.md`.
- After a write, invalidate and let the API answer; never recompute domain data with
  `setQueryData`.
- A component never sorts, decides what is next or works out a lock state: lists arrive ordered
  and states arrive as fields. Mapping a value to a label or icon is presentation.
- A dialog collects the user's choice and calls a mutation; it never computes a level.

## Before finishing

Follow `frontend/CLAUDE.md` → "Before you say a task is done". The `reviewer` agent checks the
rules; the `ui-reviewer` agent checks the result in a browser.
