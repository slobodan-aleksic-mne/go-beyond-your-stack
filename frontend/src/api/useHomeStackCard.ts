import { useQuery } from "@tanstack/react-query";

import type { HomeStackCard } from "@/types";

import { query, request } from "./client";
import { keys } from "./keys";

/** The chosen home stack's card (GET /api/home-stacks/card?stack=); used by onboarding and Profile. */
export function useHomeStackCard(stack: string) {
  return useQuery({
    queryKey: keys.homeStackCard(stack),
    enabled: stack !== "",
    queryFn: () => request<HomeStackCard>(`/api/home-stacks/card${query({ stack })}`),
  });
}
