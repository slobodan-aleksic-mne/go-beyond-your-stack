import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { command, query, request, send, userUrl } from "@/api/client";
import { journeyKeys, keys } from "@/api/keys";
import { usePageUser } from "@/hooks/usePageUser";
import type {
  SkillCreate,
  SkillEdit,
  SkillFilter,
  SkillOption,
  SkillSort,
  UserSkills,
} from "@/types";

const skill = (skillId: string) => `/skills/${encodeURIComponent(skillId)}`;

/** GET /api/users/{id}/skills?filter=&sort=: rows grouped by category, sorted by the API. */
export const useUserSkills = (userId: string, filter: SkillFilter, sort: SkillSort) =>
  useQuery({
    queryKey: keys.userSkills(userId, filter, sort),
    queryFn: () => request<UserSkills>(userUrl(userId, `/skills${query({ filter, sort })}`)),
    placeholderData: (previous) => previous,
  });

/** GET /api/users/{id}/skills/search?q=: graph matches the user doesn't have, then "add as custom". */
export function useProfileSkillSearch(q: string) {
  const { userId } = usePageUser();
  return useQuery({
    queryKey: keys.skillSearch("profile", q),
    queryFn: () => request<SkillOption[]>(userUrl(userId, `/skills/search${query({ q })}`)),
    enabled: q.trim().length > 0,
    placeholderData: (previous) => previous,
  });
}

function useSkillWrite<T>(fn: (input: T) => Promise<void>) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: fn,
    onSuccess: () => {
      // Skills decide the gap, head start and carry-over, so every journey view refreshes.
      journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey }));
    },
  });
}

/** POST /api/users/{id}/skills: a graph skill or a custom one, with level and years (422). */
export const useAddSkill = (userId: string) =>
  useSkillWrite((s: SkillCreate) => command(userUrl(userId, "/skills"), send("POST", s)));

/** PUT /api/users/{id}/skills/{skill}: years and level, or a learned skill's level. */
export const useUpdateSkill = (userId: string) =>
  useSkillWrite(({ skillId, ...edit }: SkillEdit) =>
    command(userUrl(userId, skill(skillId)), send("PUT", edit)),
  );

/** DELETE /api/users/{id}/skills/{skill} */
export const useRemoveSkill = (userId: string) =>
  useSkillWrite((skillId: string) => command(userUrl(userId, skill(skillId)), send("DELETE")));
