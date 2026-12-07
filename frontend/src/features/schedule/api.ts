import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { request, send, userUrl } from "@/api/client";
import { journeyKeys, keys } from "@/api/keys";
import type { ScheduleUpdate, ScheduleView } from "@/types";

/** GET /api/users/{id}/schedule: the study plan, finish date and behind notice. */
export const useSchedule = (userId: string | undefined) =>
  useQuery({
    queryKey: keys.schedule(userId ?? ""),
    queryFn: () => request<ScheduleView>(userUrl(userId ?? "", "/schedule")),
    enabled: !!userId,
  });

/** Week plans and "about N weeks" use the hours too, so every journey view refreshes. */
function useScheduleWrite<T>(
  fn: (userId: string, input: T) => Promise<ScheduleView>,
  userId: string,
) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: T) => fn(userId, input),
    onSuccess: (view) => {
      client.setQueryData(keys.schedule(userId), view);
      journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey }));
    },
  });
}

/** PUT /api/users/{id}/schedule: hours a day and study days; the plan starts again today. */
export const useSaveSchedule = (userId: string) =>
  useScheduleWrite(
    (id, u: ScheduleUpdate) => request<ScheduleView>(userUrl(id, "/schedule"), send("PUT", u)),
    userId,
  );

/** POST /api/users/{id}/schedule/recalculate: accept the later finish date after missed days. */
export const useRecalculate = (userId: string) =>
  useScheduleWrite(
    (id, _: undefined) => request<ScheduleView>(userUrl(id, "/schedule/recalculate"), send("POST")),
    userId,
  );
