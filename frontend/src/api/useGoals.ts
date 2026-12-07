import { useQuery, type QueryClient } from "@tanstack/react-query";

import type { GoalList } from "@/types";

import { ApiError, request, userUrl } from "./client";
import { keys } from "./keys";

const NO_PATH = "No learning path yet. Review your gap, then generate the path.";

export const goalsQuery = (userId: string) => ({
  queryKey: keys.goals(userId),
  queryFn: () => request<GoalList>(userUrl(userId, "/goals")),
});

/** GET /api/v1/users/{user_id}/goals: the goals, newest first (active, or just finished). */
export const useGoals = (userId: string | undefined) =>
  useQuery({ ...goalsQuery(userId ?? ""), enabled: Boolean(userId) });

/** The latest goal's built path id, for the routes under …/paths/{path_id}; a 404 before a path
 * is generated, as the path routes answer. Shares the goals query (refetched once invalidated). */
export async function activePathId(client: QueryClient, userId: string): Promise<string> {
  const goals = await client.fetchQuery({ ...goalsQuery(userId), staleTime: 1000 });
  const id = goals.items[0]?.pathId;
  if (!id) throw new ApiError(404, NO_PATH, {}, "not_found");
  return id;
}
