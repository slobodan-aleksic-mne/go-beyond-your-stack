import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { query, request, send, userUrl } from "@/api/client";
import { journeyKeys, keys } from "@/api/keys";
import { usePageUser } from "@/hooks/usePageUser";
import type {
  SkillCreate,
  SkillEdit,
  SkillFilter,
  SkillOption,
  SkillSort,
  OptionPageOf,
  UserSkills,
} from "@/types";

const skill = (skillId: string) => `/skills/${encodeURIComponent(skillId)}`;

/** GET /api/v1/users/{user_id}/skills?filter=&sort=: rows grouped by category, sorted by the API. */
export const useUserSkills = (userId: string, filter: SkillFilter, sort: SkillSort) =>
  useQuery({
    queryKey: keys.userSkills(userId, filter, sort),
    queryFn: () => request<UserSkills>(userUrl(userId, `/skills${query({ filter, sort })}`)),
    placeholderData: (previous) => previous,
  });

/** GET /api/v1/users/{user_id}/skill-options?q=: graph matches the user doesn't have, then "add
 * as custom". */
export function useProfileSkillSearch(q: string) {
  const { userId } = usePageUser();
  return useQuery({
    queryKey: keys.skillSearch("profile", q),
    queryFn: () =>
      request<OptionPageOf<SkillOption>>(userUrl(userId, `/skill-options${query({ q })}`)).then(
        (p) => p.items,
      ),
    enabled: q.trim().length > 0,
    placeholderData: (previous) => previous,
  });
}

function useSkillWrite<T>(fn: (input: T) => Promise<UserSkills>) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: fn,
    onSuccess: () => {
      // Skills decide the gap, head start and carry-over, so every journey view refreshes.
      journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey }));
    },
  });
}

/** POST /api/v1/users/{user_id}/skills: one graph or custom skill (with its missing parents),
 * level and years (422); answers with the updated list. */
export const useAddSkill = (userId: string) =>
  useSkillWrite((s: SkillCreate) =>
    request<UserSkills>(userUrl(userId, "/skills"), send("POST", s)),
  );

/** PATCH /api/v1/users/{user_id}/skills/{skill_id}: years and level, or a learned skill's level. */
export const useUpdateSkill = (userId: string) =>
  useSkillWrite(({ skillId, ...edit }: SkillEdit) =>
    request<UserSkills>(userUrl(userId, skill(skillId)), send("PATCH", edit)),
  );

/** DELETE /api/v1/users/{user_id}/skills/{skill_id}: the skill and every skill that builds on it. */
export const useRemoveSkill = (userId: string) =>
  useSkillWrite((skillId: string) =>
    request<UserSkills>(userUrl(userId, skill(skillId)), send("DELETE")),
  );
