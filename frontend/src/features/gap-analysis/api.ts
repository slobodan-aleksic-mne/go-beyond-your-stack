import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { ApiError } from "@/api/client";
import { keys } from "@/api/keys";
import type { GapItem, GapSkillAdd, GapView, SuggestionStatus } from "@/types";

import gapMock from "./mocks/gap.json";

// Mock state: persists until reload. Each function keeps the signature of its real endpoint.
let gapState = structuredClone(gapMock) as GapView;

function findItem(skillId: string): GapItem {
  const item = gapState.items.find((i) => i.skillId === skillId);
  if (!item) throw new ApiError(404, "Skill is not in the gap");
  return item;
}

/** Mock only: records the user's choice; the real API stores it and recomputes the gap. */
function setStatus(skillId: string, status: SuggestionStatus): GapView {
  findItem(skillId);
  gapState = {
    ...gapState,
    items: gapState.items.map((i) => (i.skillId === skillId ? { ...i, status } : i)),
  };
  return gapState;
}

/** GET /api/users/{userId}/gap — items arrive in display order. */
export async function getGap(_userId: string): Promise<GapView> {
  return gapState;
}

/** POST /api/users/{userId}/gap/suggestions/{skillId}/approve — idempotent. */
export async function approveSuggestion(_userId: string, skillId: string): Promise<GapView> {
  return setStatus(skillId, "approved");
}

/** POST /api/users/{userId}/gap/suggestions/{skillId}/reject — idempotent. */
export async function rejectSuggestion(_userId: string, skillId: string): Promise<GapView> {
  return setStatus(skillId, "rejected");
}

/**
 * POST /api/users/{userId}/gap/skills — the user adds a skill to the gap.
 * Mock only: it can re-add a skill it already knows; the API looks up any skill.
 */
export async function addGapSkill(_userId: string, input: GapSkillAdd): Promise<GapView> {
  findItem(input.skillId);
  gapState = {
    ...gapState,
    items: gapState.items.map((i) =>
      i.skillId === input.skillId
        ? { ...i, status: "approved", targetLevel: input.targetLevel }
        : i,
    ),
  };
  return gapState;
}

/** DELETE /api/users/{userId}/gap/skills/{skillId} — the user removes a skill from the gap. */
export async function removeGapSkill(_userId: string, skillId: string): Promise<GapView> {
  findItem(skillId);
  gapState = { ...gapState, items: gapState.items.filter((i) => i.skillId !== skillId) };
  return gapState;
}

export function useGap(userId: string) {
  return useQuery({ queryKey: keys.gap(userId), queryFn: () => getGap(userId) });
}

/** Any change to the gap can change the path, so both reload. */
function useGapMutation<T>(userId: string, fn: (userId: string, arg: T) => Promise<GapView>) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (arg: T) => fn(userId, arg),
    onSuccess: () => {
      void qc.invalidateQueries({ queryKey: keys.gap(userId) });
      void qc.invalidateQueries({ queryKey: keys.path(userId) });
    },
  });
}

export const useApproveSuggestion = (userId: string) => useGapMutation(userId, approveSuggestion);
export const useRejectSuggestion = (userId: string) => useGapMutation(userId, rejectSuggestion);
export const useAddGapSkill = (userId: string) => useGapMutation(userId, addGapSkill);
export const useRemoveGapSkill = (userId: string) => useGapMutation(userId, removeGapSkill);
