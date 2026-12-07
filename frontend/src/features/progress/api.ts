import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { ApiError, command, request, send, userUrl } from "@/api/client";
import { journeyKeys, keys } from "@/api/keys";
import { useJourneyPost } from "@/api/useJourneyPost";
import { usePageUser } from "@/hooks/usePageUser";
import type {
  Checklist,
  ExplainAnswer,
  ExplainKind,
  ProgressView,
  Quiz,
  QuizAnswers,
  QuizResult,
  StepContent,
} from "@/types";

const step = (skillId: string) => `/progress/steps/${encodeURIComponent(skillId)}`;

/** GET /api/users/{id}/progress: next step with its exercise, what changed, stats and badges. */
export function useProgress(userId: string) {
  return useQuery({
    queryKey: keys.progress(userId),
    queryFn: () => request<ProgressView>(userUrl(userId, "/progress")),
    retry: (n, e) => !(e instanceof ApiError && e.status === 404) && n < 1,
  });
}

/** GET …/path/steps/{skill}/content for the current step: the transfer note (same cache as Path). */
export const useStepTransfer = (userId: string, skillId: string) =>
  useQuery({
    queryKey: keys.stepContent(userId, skillId),
    queryFn: () =>
      request<StepContent>(userUrl(userId, `/path/steps/${encodeURIComponent(skillId)}/content`)),
  });

const aiStep = (skillId: string, rest: string) =>
  `/path/steps/${encodeURIComponent(skillId)}/${rest}`;

/** POST …/path/steps/{skill}/explain: one fixed "explain more" action, answered by the AI. */
export const useExplain = (userId: string, skillId: string) =>
  useMutation({
    mutationFn: (kind: ExplainKind) =>
      request<ExplainAnswer>(userUrl(userId, aiStep(skillId, "explain")), send("POST", { kind })),
  });

/** GET …/path/steps/{skill}/quiz: the AI's level quiz, loaded only when the user asks for it. */
export const useQuiz = (userId: string, skillId: string, enabled: boolean, attempt = 1) =>
  useQuery({
    queryKey: keys.quiz(userId, skillId, attempt),
    queryFn: () => request<Quiz>(userUrl(userId, `${aiStep(skillId, "quiz")}?attempt=${attempt}`)),
    enabled,
    retry: false,
  });

/** POST …/path/steps/{skill}/quiz: the API scores the answers and suggests a level. */
export const useAnswerQuiz = (userId: string, skillId: string) =>
  useMutation({
    mutationFn: (body: QuizAnswers) =>
      request<QuizResult>(userUrl(userId, aiStep(skillId, "quiz")), send("POST", body)),
  });

/** Every write here moves the journey, so every journey query refreshes. */
function useJourneyWrite<T>(fn: (userId: string, input: T) => Promise<void>) {
  const client = useQueryClient();
  const { userId } = usePageUser();
  return useMutation({
    mutationFn: (input: T) => fn(userId, input),
    onSuccess: () => journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey })),
  });
}

/** PUT /api/users/{id}/skills/{skill}/level: a separate, optional write; levels never go down. */
export const useSetLevel = () =>
  useJourneyWrite((userId, { skillId, level }: { skillId: string; level: number }) =>
    command(
      userUrl(userId, `/skills/${encodeURIComponent(skillId)}/level`),
      send("PUT", { level }),
    ),
  );

/** PUT /api/users/{id}/home-stack: the finished path's stack becomes the home stack. */
export function useSetHomeStack() {
  const client = useQueryClient();
  const { userId } = usePageUser();
  return useMutation({
    mutationFn: (homeStack: string) =>
      request<{ message: string }>(userUrl(userId, "/home-stack"), send("PUT", { homeStack })),
    // Distances, head starts and carry-over all depend on it.
    onSuccess: () => journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey })),
  });
}

/** POST …/progress/steps/{skill}/done: only the current step; changes progress, never the level. */
export const useMarkDone = () =>
  useJourneyWrite((userId, skillId: string) =>
    command(userUrl(userId, `${step(skillId)}/done`), send("POST")),
  );

/** POST …/progress/path-change/seen: the user read what the new version means; idempotent. */
export const useSeePathChange = () => useJourneyPost("/progress/path-change/seen");

/** GET …/progress/steps/{skill}/checklist: ticked items, and whether Mark as done unlocks. */
export const useChecklist = (userId: string, skillId: string) =>
  useQuery({
    queryKey: keys.checklist(userId, skillId),
    queryFn: () => request<Checklist>(userUrl(userId, `${step(skillId)}/checklist`)),
  });

/** PUT …/progress/steps/{skill}/checklist/{item}: tick or untick one item. */
export function useToggleItem(userId: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ skillId, index }: { skillId: string; index: number }) =>
      command(userUrl(userId, `${step(skillId)}/checklist/${index}`), send("PUT")),
    onSuccess: (_, v) =>
      void client.invalidateQueries({ queryKey: keys.checklist(userId, v.skillId) }),
  });
}
