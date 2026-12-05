import { useQuery } from "@tanstack/react-query";

import { keys } from "@/api/keys";
import type { Health } from "@/types";

import healthMock from "./mocks/health.json";

/** GET /api/health — mock only until the backend runs; says plainly that data is mocked. */
export async function getHealth(): Promise<Health> {
  return healthMock as Health;
}

export function useHealth() {
  return useQuery({ queryKey: keys.health, queryFn: getHealth, staleTime: 60_000 });
}
