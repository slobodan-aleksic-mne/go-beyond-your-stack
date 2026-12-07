import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { request, send, userUrl } from "@/api/client";
import { journeyKeys, keys } from "@/api/keys";
import { goalsQuery } from "@/api/useGoals";
import type { Goal, PathBadges, Profile } from "@/types";

/** GET /api/v1/users/{user_id}: header line, badges and the four facts, all from the API. */
export const useProfile = (userId: string) =>
  useQuery({
    queryKey: keys.profile(userId),
    queryFn: () => request<Profile>(userUrl(userId)),
  });

/** The goal card: the latest goal from GET …/goals (null before one is set). */
export const useGoalCard = (userId: string) =>
  useQuery({ ...goalsQuery(userId), select: (list): Goal | null => list.items[0] ?? null });

/** PATCH /api/v1/users/{user_id} { homeStack }: a stack from GET /api/v1/home-stacks; every
 * journey view refreshes. */
export function useSetHomeStack(userId: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (homeStack: string) =>
      request<Profile>(userUrl(userId), send("PATCH", { homeStack })),
    onSuccess: () => {
      journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey }));
      void client.invalidateQueries({ queryKey: keys.session });
    },
  });
}

/** PATCH /api/v1/users/{user_id} { name }: validated by the API (required, up to 60). */
export function useRename(userId: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (name: string) => request<Profile>(userUrl(userId), send("PATCH", { name })),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: keys.profile(userId) });
      void client.invalidateQueries({ queryKey: keys.session });
    },
  });
}

/** GET …/paths/{path_id}/badges: one path's badges, for the profile's badge dialog. */
export const usePathBadges = (userId: string, path: string) =>
  useQuery({
    queryKey: [...keys.profile(userId), "badges", path],
    queryFn: () =>
      request<PathBadges>(userUrl(userId, `/paths/${encodeURIComponent(path)}/badges`)),
  });
