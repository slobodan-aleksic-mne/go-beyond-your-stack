import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import type { Setting, SettingId, SettingList } from "@/types";

import { request, send, userUrl } from "./client";
import { journeyKeys, keys } from "./keys";

/** GET /api/v1/users/{user_id}/settings: ai-assistance, study-hours and study-days. */
export const useSettings = (userId: string | undefined) =>
  useQuery({
    queryKey: keys.settings(userId ?? ""),
    queryFn: () => request<SettingList>(userUrl(userId ?? "", "/settings")),
    enabled: Boolean(userId),
  });

/** One setting by id, from the list. */
export const settingOf = <I extends SettingId>(list: SettingList | undefined, id: I) =>
  list?.items.find((s): s is Extract<Setting, { id: I }> => s.id === id);

/** PATCH /api/v1/users/{user_id}/settings/{setting_id} { value }. The AI switch changes every AI
 * result and the study plan every finish date, so every query but health refetches. */
export function useUpdateSetting(userId: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ id, value }: { id: SettingId; value: Setting["value"] }) =>
      request<Setting>(userUrl(userId, `/settings/${id}`), send("PATCH", { value })),
    onSuccess: (saved) => {
      client.setQueryData<SettingList>(
        keys.settings(userId),
        (list) => list && { items: list.items.map((s) => (s.id === saved.id ? saved : s)) },
      );
      if (saved.id === "ai-assistance")
        void client.invalidateQueries({ predicate: (q) => q.queryKey[0] !== keys.health[0] });
      else journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey }));
    },
  });
}
