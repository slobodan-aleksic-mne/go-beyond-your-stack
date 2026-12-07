import { useQuery } from "@tanstack/react-query";

import type { HomeStackCard } from "@/types";

import { API, request } from "./client";
import { keys } from "./keys";

/** The chosen home stack's card (GET /api/v1/home-stacks/{stack_id}); onboarding and Profile. */
export function useHomeStackCard(stack: string) {
  return useQuery({
    queryKey: keys.homeStackCard(stack),
    enabled: stack !== "",
    queryFn: () => request<HomeStackCard>(`${API}/home-stacks/${encodeURIComponent(stack)}`),
  });
}
