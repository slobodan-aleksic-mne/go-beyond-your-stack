import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { request, send } from "@/api/client";
import { keys } from "@/api/keys";
import type { AiStatus } from "@/types";

/** GET /api/health: whether the LLM provider answers, for the header chip. */
export const useAiStatus = () =>
  useQuery({ queryKey: keys.health, queryFn: () => request<AiStatus>("/api/health") });

/** PUT /api/ai: the AI assistance switch. Every AI result changes (AI or its labelled
 * fallback), so every query refetches. */
export function useSetAi() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (enabled: boolean) => request<AiStatus>("/api/ai", send("PUT", { enabled })),
    // A health read already on its way must not land after the switch with the old state.
    onMutate: () => client.cancelQueries({ queryKey: keys.health }),
    onSuccess: (status) => {
      client.setQueryData(keys.health, status);
      void client.invalidateQueries({ predicate: (q) => q.queryKey[0] !== keys.health[0] });
    },
  });
}
