import { useQuery } from "@tanstack/react-query";

import { goalsQuery } from "@/api/useGoals";
import type { GoalList, JourneyState } from "@/types";

/** The latest goal as the journey reads it: active, or just finished (where it was saved). */
const journeyOf = (list: GoalList): JourneyState => ({
  active: list.items[0]?.isActive ?? false,
  finished: list.items[0]?.finished ?? null,
  homeStackOffer: list.homeStackOffer,
});

/** GET /api/v1/users/{user_id}/goals: is a goal active, or was the last one just finished. */
export const useJourney = (userId: string | undefined) =>
  useQuery({ ...goalsQuery(userId ?? ""), enabled: Boolean(userId), select: journeyOf });
