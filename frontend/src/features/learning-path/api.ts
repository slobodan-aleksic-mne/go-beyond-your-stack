import { useQuery } from "@tanstack/react-query";

import { ApiError, request, userUrl } from "@/api/client";
import { keys } from "@/api/keys";
import type { PathView, StepContent } from "@/types";

/** GET /api/users/{id}/path: the active version (404 before one is generated). */
export function usePath(userId: string) {
  return useQuery({
    queryKey: keys.path(userId),
    queryFn: () => request<PathView>(userUrl(userId, "/path")),
    retry: (n, e) => !(e instanceof ApiError && e.status === 404) && n < 1,
  });
}

/** GET …/path/steps/{skill}/content: cached AI notes, or the template when the AI fails. */
export const useStepContent = (userId: string, skillId: string) =>
  useQuery({
    queryKey: keys.stepContent(userId, skillId),
    queryFn: () =>
      request<StepContent>(userUrl(userId, `/path/steps/${encodeURIComponent(skillId)}/content`)),
  });
