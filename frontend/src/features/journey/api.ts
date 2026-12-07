import { useQuery } from "@tanstack/react-query";

import { request, userUrl } from "@/api/client";
import { keys } from "@/api/keys";
import type { JourneyState } from "@/types";

/** GET /api/users/{id}/journey: is a goal active, or was the last one just finished. */
export const useJourney = (userId: string | undefined) =>
  useQuery({
    queryKey: keys.journey(userId ?? ""),
    queryFn: () => request<JourneyState>(userUrl(userId ?? "", "/journey")),
    enabled: Boolean(userId),
  });
