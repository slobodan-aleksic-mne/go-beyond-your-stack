import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { ApiError } from "@/api/client";
import { keys } from "@/api/keys";
import type { GapCustomSkillAdd, GapItem, GapSkillAdd, GapView } from "@/types";

import gapMock from "./mocks/gap.json";

// Mock state: persists until reload. Each function keeps the signature of its real endpoint.
let gapState = structuredClone(gapMock) as GapView;

/** Mock only: applies a change to one item, wherever the API grouped it. */
function updateItems(skillId: string, change: (items: GapItem[]) => GapItem[]): GapView {
  if (!gapState.groups.some((g) => g.items.some((i) => i.skillId === skillId))) {
    throw new ApiError(404, "That skill is not in your gap.");
  }
  gapState = {
    ...gapState,
    groups: gapState.groups.map((g) => ({ ...g, items: change(g.items) })),
  };
  return gapState;
}

/** GET /api/users/{userId}/gap — groups and items arrive in display order. */
export async function getGap(_userId: string): Promise<GapView> {
  return gapState;
}

/** POST /api/users/{userId}/gap/suggestions/{skillId}/approve — idempotent. */
export async function approveSuggestion(_userId: string, skillId: string): Promise<GapView> {
  return updateItems(skillId, (items) =>
    items.map((i) => (i.skillId === skillId ? { ...i, status: "approved" } : i)),
  );
}

/** POST /api/users/{userId}/gap/skills — adds an existing skill to the gap. */
export async function addGapSkill(_userId: string, input: GapSkillAdd): Promise<GapView> {
  return updateItems(input.skillId, (items) =>
    items.map((i) =>
      i.skillId === input.skillId
        ? { ...i, status: "approved", targetLevel: input.targetLevel }
        : i,
    ),
  );
}

/**
 * POST /api/users/{userId}/gap/custom-skills — creates a custom skill and adds it to the gap in
 * one call. Mock only: the API validates the name, matches aliases and picks the group.
 */
export async function addCustomGapSkill(
  _userId: string,
  input: GapCustomSkillAdd,
): Promise<GapView> {
  const item: GapItem = {
    skillId: crypto.randomUUID(),
    name: input.name.trim(),
    source: "custom",
    status: "approved",
    currentLevel: null,
    targetLevel: input.targetLevel,
    reason: "Not in the skill graph or the AI suggestions.",
  };
  gapState = {
    ...gapState,
    groups: gapState.groups.map((g) =>
      g.id === "custom" ? { ...g, items: [...g.items, item] } : g,
    ),
  };
  return gapState;
}

/** DELETE /api/users/{userId}/gap/skills/{skillId} — removes a skill or a suggestion. */
export async function removeGapSkill(_userId: string, skillId: string): Promise<GapView> {
  return updateItems(skillId, (items) => items.filter((i) => i.skillId !== skillId));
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
export const useAddGapSkill = (userId: string) => useGapMutation(userId, addGapSkill);
export const useAddCustomGapSkill = (userId: string) => useGapMutation(userId, addCustomGapSkill);
export const useRemoveGapSkill = (userId: string) => useGapMutation(userId, removeGapSkill);
