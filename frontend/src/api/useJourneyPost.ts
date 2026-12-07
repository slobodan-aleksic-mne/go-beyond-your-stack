import { useMutation, useQueryClient } from "@tanstack/react-query";

import { usePageUser } from "@/hooks/usePageUser";

import { command, send, userUrl } from "./client";
import { journeyKeys } from "./keys";

/** A bodyless POST /api/users/{id}{path} that moves the journey, so every journey query refreshes. */
export function useJourneyPost(path: string) {
  const client = useQueryClient();
  const { userId } = usePageUser();
  return useMutation({
    mutationFn: () => command(userUrl(userId, path), send("POST")),
    onSuccess: () => journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey })),
  });
}
