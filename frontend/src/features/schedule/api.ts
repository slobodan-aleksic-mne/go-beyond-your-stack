import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { request, send, userUrl } from "@/api/client";
import { journeyKeys } from "@/api/keys";
import { progressQuery } from "@/api/progressReport";
import { settingOf, useSettings, useUpdateSetting } from "@/api/useSettings";
import type { ScheduleStatus } from "@/types";

/** The study plan's finish date and behind notice, from the active path's progress report. */
export const useScheduleStatus = (userId: string) =>
  useQuery({ ...progressQuery(useQueryClient(), userId), select: (r) => r.schedule });

/** The plan itself: the study-hours and study-days settings, with their choices. */
export function useStudyPlan(userId: string) {
  const settings = useSettings(userId);
  return {
    ...settings,
    hours: settingOf(settings.data, "study-hours"),
    days: settingOf(settings.data, "study-days"),
  };
}

/** PATCH …/settings/study-hours or study-days { value }: the plan starts again today. */
export const useSaveStudyPlan = (userId: string) => useUpdateSetting(userId);

/** POST /api/v1/users/{user_id}/schedule-restarts: accept the later finish date after missed days. */
export function useRecalculate(userId: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: () => request<ScheduleStatus>(userUrl(userId, "/schedule-restarts"), send("POST")),
    onSuccess: () => journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey })),
  });
}
