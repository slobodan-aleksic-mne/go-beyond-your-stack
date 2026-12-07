import { useQuery } from "@tanstack/react-query";

import { request } from "@/api/client";
import { keys } from "@/api/keys";
import { settingOf, useSettings, useUpdateSetting } from "@/api/useSettings";
import type { AiStatus, Health } from "@/types";

/** GET /api/health (whether the LLM provider answers) with the user's ai-assistance setting, as
 * the header chip shows them. The words are the client's; the states are the API's. */
export function useAiStatus(userId: string) {
  const health = useQuery({ queryKey: keys.health, queryFn: () => request<Health>("/api/health") });
  const settings = useSettings(userId);
  const enabled = settingOf(settings.data, "ai-assistance")?.value;
  const data: AiStatus | undefined =
    !health.data || enabled === undefined
      ? undefined
      : !enabled
        ? { status: "unavailable", label: "AI off", enabled: false }
        : health.data.ai === "online"
          ? { status: "online", label: "AI online", enabled: true }
          : { status: "unavailable", label: "AI unavailable", enabled: true };
  return { data };
}

/** The AI assistance switch: PATCH …/settings/ai-assistance. */
export const useSetAi = (userId: string) => {
  const update = useUpdateSetting(userId);
  return {
    ...update,
    mutate: (enabled: boolean, options?: Parameters<typeof update.mutate>[1]) =>
      update.mutate({ id: "ai-assistance", value: enabled }, options),
  };
};
