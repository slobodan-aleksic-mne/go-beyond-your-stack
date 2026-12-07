import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { command, request, send, userUrl } from "@/api/client";
import { journeyKeys, keys } from "@/api/keys";
import type { GoalCard, PathBadges, Profile } from "@/types";

/** GET /api/users/{id}/profile: header line, badges and the four facts, all from the API. */
export const useProfile = (userId: string) =>
  useQuery({
    queryKey: keys.profile(userId),
    queryFn: () => request<Profile>(userUrl(userId, "/profile")),
  });

/** GET /api/users/{id}/goal-card: the goal card with path progress. */
export const useGoalCard = (userId: string) =>
  useQuery({
    queryKey: keys.goalCard(userId),
    queryFn: () => request<GoalCard>(userUrl(userId, "/goal-card")),
  });

/** PUT /api/users/{id}: the name, validated by the API (required, up to 60). */
/** PUT /api/users/{id}/home-stack: a stack from GET /api/home-stacks; every journey view refreshes. */
export function useSetHomeStack(userId: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (homeStack: string) =>
      request<{ message: string }>(userUrl(userId, "/home-stack"), send("PUT", { homeStack })),
    onSuccess: () => journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey })),
  });
}

export function useRename(userId: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (name: string) => command(userUrl(userId), send("PUT", { name })),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: keys.profile(userId) });
      void client.invalidateQueries({ queryKey: keys.me });
    },
  });
}

/** GET /api/users/{id}/badges/{path}: one path's badges, for the profile's badge dialog. */
export const usePathBadges = (userId: string, path: string) =>
  useQuery({
    queryKey: [...keys.profile(userId), "badges", path],
    queryFn: () => request<PathBadges>(userUrl(userId, `/badges/${encodeURIComponent(path)}`)),
  });
