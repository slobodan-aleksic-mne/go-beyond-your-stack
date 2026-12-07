import type { StepContent } from "@/types";

import { ApiError, request, userUrl } from "./client";

/** GET /api/v1/users/{user_id}/skills/{skill_id}/contents: the step's notes (cached AI notes, or
 * the template when the AI fails); shared by Path and Progress under one query key. */
export const fetchStepContent = (userId: string, skillId: string) =>
  request<{ items: StepContent[] }>(
    userUrl(userId, `/skills/${encodeURIComponent(skillId)}/contents`),
  ).then((list) => {
    const content = list.items[0];
    if (!content) throw new ApiError(404, "This step has no notes yet.", {}, "not_found");
    return content;
  });
