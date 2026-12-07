import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { ApiError, command, request, send, userUrl } from "@/api/client";
import { journeyKeys, keys } from "@/api/keys";
import { usePageUser } from "@/hooks/usePageUser";
import type { GoalChoice, GoalPreview, StackOption } from "@/types";

type GoalOptions = {
  stacks: StackOption[];
  projectExamples: string[];
  homeStack: string;
};

// The change-goal hooks, shared by Profile (goal card) and Progress (sidebar).

/** GET /api/users/{id}/goal/options: stacks with distance from the home stack, project examples. */
export function useGoalOptions() {
  const { userId } = usePageUser();
  return useQuery({
    queryKey: ["goal-options"],
    queryFn: () => request<GoalOptions>(userUrl(userId, "/goal/options")),
  });
}

/** POST /api/users/{id}/goal/preview: a dry run, no writes and no lock. */
export function useGoalPreview(userId: string, choice: GoalChoice | null) {
  return useQuery({
    queryKey: keys.goalPreview(userId, JSON.stringify(choice)),
    queryFn: () =>
      choice
        ? request<GoalPreview>(userUrl(userId, "/goal/preview"), send("POST", choice))
        : Promise.reject(new ApiError(422, "Pick a goal.")),
    enabled: choice !== null,
    placeholderData: (previous) => previous,
  });
}

/** PUT /api/users/{id}/goal: deactivates the old goal and inserts the new one in one transaction. */
export function useSwitchGoal() {
  const client = useQueryClient();
  const { userId } = usePageUser();
  return useMutation({
    mutationFn: (choice: GoalChoice) => command(userUrl(userId, "/goal"), send("PUT", choice)),
    onSuccess: () => journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey })),
  });
}
