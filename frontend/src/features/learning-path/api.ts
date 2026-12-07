import { useQuery, useQueryClient } from "@tanstack/react-query";

import { ApiError, request, userUrl } from "@/api/client";
import { keys } from "@/api/keys";
import { fetchStepContent } from "@/api/stepContent";
import { activePathId } from "@/api/useGoals";
import type { Path } from "@/types";

/** GET /api/v1/users/{user_id}/paths/{path_id}: the active version (404 before one is generated). */
export function usePath(userId: string) {
  const client = useQueryClient();
  return useQuery({
    queryKey: keys.path(userId),
    queryFn: async () =>
      request<Path>(userUrl(userId, `/paths/${await activePathId(client, userId)}`)),
    retry: (n, e) => !(e instanceof ApiError && e.status === 404) && n < 1,
  });
}

/** The step's notes (GET …/skills/{skill_id}/contents). */
export const useStepContent = (userId: string, skillId: string) =>
  useQuery({
    queryKey: keys.stepContent(userId, skillId),
    queryFn: () => fetchStepContent(userId, skillId),
  });
