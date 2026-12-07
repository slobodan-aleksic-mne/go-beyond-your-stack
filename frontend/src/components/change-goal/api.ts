import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { ApiError, request, send, userUrl } from "@/api/client";
import { journeyKeys, keys } from "@/api/keys";
import { usePageUser } from "@/hooks/usePageUser";
import type { Goal, GoalChoice, GoalPreview, StackOption } from "@/types";

type GoalOptions = {
  stacks: StackOption[];
  projectExamples: string[];
  homeStack: string;
};

// The change-goal hooks, shared by Profile (goal card) and Progress (sidebar).

/** GET /api/v1/users/{user_id}/goal-options: stacks with distance from the home stack, project examples. */
export function useGoalOptions() {
  const { userId } = usePageUser();
  return useQuery({
    queryKey: ["goal-options"],
    queryFn: () => request<GoalOptions>(userUrl(userId, "/goal-options")),
  });
}

/** A choice the API can preview: a role needs its stack, a project its description. */
const isComplete = (c: GoalChoice) =>
  c.type === "project"
    ? c.description.trim() !== ""
    : c.type === "role"
      ? !!(c.roleId && c.stackId)
      : true;

/** POST /api/v1/users/{user_id}/goal-previews: a dry run, no writes and no lock. */
export function useGoalPreview(userId: string, choice: GoalChoice | null) {
  return useQuery({
    queryKey: keys.goalPreview(userId, JSON.stringify(choice)),
    queryFn: () =>
      choice
        ? request<GoalPreview>(userUrl(userId, "/goal-previews"), send("POST", choice))
        : Promise.reject(new ApiError(422, "Pick a goal.")),
    enabled: choice !== null && isComplete(choice),
  });
}

/** POST /api/v1/users/{user_id}/goals: deactivates the old goal and inserts the new one in one transaction. */
export function useSwitchGoal() {
  const client = useQueryClient();
  const { userId } = usePageUser();
  return useMutation({
    mutationFn: (choice: GoalChoice) =>
      request<Goal>(userUrl(userId, "/goals"), send("POST", choice)),
    onSuccess: () => journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey })),
  });
}
