import type { QueryClient } from "@tanstack/react-query";

import type { ProgressReportList } from "@/types";

import { ApiError, request, userUrl } from "./client";
import { keys } from "./keys";
import { activePathId } from "./useGoals";

/** GET …/paths/{path_id}/progress-reports for the active path: its one report (next step,
 * changes, stats, badges, and the study plan's finish date). Progress and the study plan share it. */
export const progressQuery = (client: QueryClient, userId: string) => ({
  queryKey: keys.progress(userId),
  queryFn: async () => {
    const pathId = await activePathId(client, userId);
    const list = await request<ProgressReportList>(
      userUrl(userId, `/paths/${pathId}/progress-reports`),
    );
    const report = list.items[0];
    if (!report) throw new ApiError(404, "No progress yet.", {}, "not_found");
    return report;
  },
  retry: (n: number, e: Error) => !(e instanceof ApiError && e.status === 404) && n < 1,
});
