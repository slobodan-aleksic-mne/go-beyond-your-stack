import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { ApiError, request, send, userUrl } from "@/api/client";
import { journeyKeys, keys } from "@/api/keys";
import { progressQuery } from "@/api/progressReport";
import { fetchStepContent } from "@/api/stepContent";
import { activePathId } from "@/api/useGoals";
import { usePageUser } from "@/hooks/usePageUser";
import type {
  Checklist,
  ExplainAnswer,
  ExplainKind,
  Quiz,
  QuizAnswers,
  QuizList,
  QuizResult,
} from "@/types";

const skill = (skillId: string, rest = "") => `/skills/${encodeURIComponent(skillId)}${rest}`;

/** The active path's progress report (shared with the study plan). */
export function useProgress(userId: string) {
  return useQuery(progressQuery(useQueryClient(), userId));
}

/** The current step's transfer note (same cache as Path). */
export const useStepTransfer = (userId: string, skillId: string) =>
  useQuery({
    queryKey: keys.stepContent(userId, skillId),
    queryFn: () => fetchStepContent(userId, skillId),
  });

/** POST …/skills/{skill_id}/explanations: one fixed "explain more" action, answered by the AI. */
export const useExplain = (userId: string, skillId: string) =>
  useMutation({
    mutationFn: (kind: ExplainKind) =>
      request<ExplainAnswer>(
        userUrl(userId, skill(skillId, "/explanations")),
        send("POST", { kind }),
      ),
  });

/** GET …/skills/{skill_id}/quizzes, then …/quizzes/{quiz_id}?attempt=: the AI's level quiz,
 * loaded only when the user asks for it (a retry moves the options). */
export const useQuiz = (userId: string, skillId: string, enabled: boolean, attempt = 1) =>
  useQuery({
    queryKey: keys.quiz(userId, skillId, attempt),
    queryFn: async () => {
      const list = await request<QuizList>(userUrl(userId, skill(skillId, "/quizzes")));
      const first = list.items[0];
      if (!first) throw new ApiError(404, "This step has no quiz.", {}, "not_found");
      if (attempt === 1) return first;
      return request<Quiz>(
        userUrl(userId, skill(skillId, `/quizzes/${first.id}?attempt=${attempt}`)),
      );
    },
    enabled,
    retry: false,
  });

/** POST …/quizzes/{quiz_id}/attempts: the API scores the answers and suggests a level. */
export const useAnswerQuiz = (userId: string, skillId: string) =>
  useMutation({
    mutationFn: ({ quizId, ...body }: QuizAnswers & { quizId: string }) =>
      request<QuizResult>(
        userUrl(userId, skill(skillId, `/quizzes/${quizId}/attempts`)),
        send("POST", body),
      ),
  });

/** Every write here moves the journey, so every journey query refreshes. */
function useJourneyWrite<T = void>(fn: (userId: string, input: T) => Promise<unknown>) {
  const client = useQueryClient();
  const { userId } = usePageUser();
  return useMutation({
    mutationFn: (input: T) => fn(userId, input),
    onSuccess: () => journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey })),
  });
}

/** PATCH /api/v1/users/{user_id}/skills/{skill_id} { level }: a separate, optional write; levels
 * never go down. */
export const useSetLevel = () =>
  useJourneyWrite((userId, { skillId, level }: { skillId: string; level: number }) =>
    request(userUrl(userId, skill(skillId)), send("PATCH", { level })),
  );

/** PATCH /api/v1/users/{user_id} { homeStack }: the finished path's stack becomes the home stack. */
export const useSetHomeStack = () =>
  useJourneyWrite((userId, homeStack: string) =>
    request(userUrl(userId), send("PATCH", { homeStack })),
  );

/** POST …/skills/{skill_id}/completions: only the current step; changes progress, never the level. */
export const useMarkDone = () =>
  useJourneyWrite((userId, skillId: string) =>
    request(userUrl(userId, skill(skillId, "/completions")), send("POST")),
  );

/** PATCH …/paths/{path_id} { isChangeSeen: true }: the user read what the new version means. */
export function useSeePathChange() {
  const client = useQueryClient();
  return useJourneyWrite(async (userId) =>
    request(
      userUrl(userId, `/paths/${await activePathId(client, userId)}`),
      send("PATCH", { isChangeSeen: true }),
    ),
  );
}

/** GET …/skills/{skill_id}/checklist-items: ticked items, and whether Mark as done unlocks. */
export const useChecklist = (userId: string, skillId: string) =>
  useQuery({
    queryKey: keys.checklist(userId, skillId),
    queryFn: () => request<Checklist>(userUrl(userId, skill(skillId, "/checklist-items"))),
  });

/** PUT …/skills/{skill_id}/checklist-items/{item_id} { isDone }: tick or untick one item. */
export function useToggleItem(userId: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ skillId, index, isDone }: { skillId: string; index: number; isDone: boolean }) =>
      request(
        userUrl(userId, skill(skillId, `/checklist-items/${index}`)),
        send("PUT", { isDone }),
      ),
    onSuccess: (_, v) =>
      void client.invalidateQueries({ queryKey: keys.checklist(userId, v.skillId) }),
  });
}
