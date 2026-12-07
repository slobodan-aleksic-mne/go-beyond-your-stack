import {
  useMutation,
  useQuery,
  useQueryClient,
  type MutateOptions,
  type UseMutationResult,
} from "@tanstack/react-query";
import { useState } from "react";
import { toast } from "sonner";

import { ApiError, query, request, send, userUrl } from "@/api/client";
import { journeyKeys, keys } from "@/api/keys";
import { useJourneyPost } from "@/api/useJourneyPost";
import { usePageUser } from "@/hooks/usePageUser";
import type {
  CustomSkillDraft,
  CustomSkillDraftRequest,
  GapSkillAdd,
  GapView,
  OptionPageOf,
  PathChange,
  SkillOption,
} from "@/types";

import { useApproval } from "./components/GapApproval";

export type GapAction = "approve" | "reject" | "undo" | "remove";

/** The review actions as the status each sets (PATCH …/gap-items/{item_id} { status }). */
const STATUS = { approve: "approved", reject: "rejected", undo: "suggested" } as const;

/** A removal or review decision, and the path version the user looked at. */
type Change = { skillId: string; action: GapAction };

/** DELETE …/gap-items/{item_id}?expectedVersion=, PATCH …/gap-items/{item_id} { status }. The
 * answer is the confirmation text. */
function change(userId: string, { skillId, action }: Change, expectedVersion?: number) {
  const item = userUrl(userId, `/gap-items/${encodeURIComponent(skillId)}`);
  const [url, init] =
    action === "remove"
      ? [`${item}${query({ expectedVersion: expectedVersion?.toString() })}`, send("DELETE")]
      : [item, send("PATCH", { status: STATUS[action], expectedVersion })];
  return request<{ message: string }>(url, init).then((r) => r.message);
}

/** POST …/gap-items with a graph skill, or a custom one with the draft the user accepted. */
const addSkill = (userId: string, skill: GapSkillAdd, expectedVersion?: number) =>
  request<{ message: string }>(
    userUrl(userId, "/gap-items"),
    send("POST", { ...skill, expectedVersion }),
  ).then((r) => r.message);

/** GET …/skill-options?for=gap&q=: graph skills that can join this gap, then "add as custom". */
const searchGapSkills = (userId: string, q: string) =>
  request<OptionPageOf<SkillOption>>(
    userUrl(userId, `/skill-options${query({ for: "gap", q })}`),
  ).then((p) => p.items);

/** POST …/custom-skill-drafts: the AI drafts a custom skill (fallback labelled); no gap change. */
const draftCustomSkill = (userId: string, body: CustomSkillDraftRequest) =>
  request<CustomSkillDraft>(userUrl(userId, "/custom-skill-drafts"), send("POST", body));

export function useDraftCustomSkill() {
  const { userId } = usePageUser();
  return useMutation({
    mutationFn: (body: CustomSkillDraftRequest) => draftCustomSkill(userId, body),
  });
}

/** GET /api/v1/users/{user_id}/gap-items: the missing skills, a project's suggestions, the tree. */
export const useGap = (userId: string) =>
  useQuery({
    queryKey: keys.gap(userId),
    queryFn: () => request<GapView>(userUrl(userId, "/gap-items")),
  });

export function useGapSkillSearch(query: string) {
  const { userId } = usePageUser();
  return useQuery({
    queryKey: keys.skillSearch("gap", query),
    queryFn: () => searchGapSkills(userId, query),
    enabled: query.trim().length > 0,
    placeholderData: (previous) => previous,
  });
}

/** A gap edit: sends the version on screen; a conflict (edited elsewhere) reloads the latest. */
function useGapWrite<T, R>(fn: (userId: string, input: T, version?: number) => Promise<R>) {
  const client = useQueryClient();
  const { userId } = usePageUser();
  const refresh = () =>
    journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey }));
  return useMutation({
    mutationFn: (input: T) => {
      const gap = client.getQueryData<GapView>(keys.gap(userId));
      return fn(userId, input, gap?.mode === "stack" ? gap.version : undefined);
    },
    onSuccess: refresh,
    onError: (e) => e instanceof ApiError && e.status === 409 && refresh(),
  });
}

type PreviewRequest =
  ({ action: "add" } & GapSkillAdd) | { action: "add" | "remove"; skillId: string; name?: string };

/** POST …/gap-previews: what an add or remove would do to the built path (no writes); null when
 * no path is built yet, so the edit needs no approval. */
const previewChange = (userId: string, body: PreviewRequest) =>
  request<PathChange | null>(userUrl(userId, "/gap-previews"), send("POST", body));

/** On the Gap page, an edit on a built path is shown first and saved only once the user approves
 * it. A 404 means the skill is not in the gap (a suggestion turned down): nothing to show, so it is
 * saved at once. Any other failed preview is reported and nothing is saved. */
function useApproved<T, R>(
  m: UseMutationResult<R, Error, T>,
  toPreview: (input: T) => PreviewRequest,
) {
  const ask = useApproval();
  const { userId } = usePageUser();
  const [previewing, setPreviewing] = useState(false);
  const mutate = (input: T, options?: MutateOptions<R, Error, T>) => {
    if (!ask) return m.mutate(input, options);
    const save = () => m.mutate(input, options);
    setPreviewing(true);
    previewChange(userId, toPreview(input))
      .then((p) => (p ? ask(p, save) : save()))
      .catch((e: Error) =>
        e instanceof ApiError && e.status === 404 ? save() : toast.error(e.message),
      )
      .finally(() => setPreviewing(false));
  };
  return { ...m, mutate, isPending: m.isPending || previewing };
}

/** Removes a skill, or reviews a suggestion. Approving is an add and turning down an approved one
 * a removal, so on a built path they are previewed too (a suggestion that never joined the gap has
 * nothing to preview and is saved at once). */
export function useGapChange() {
  const m = useGapWrite(change);
  return useApproved(m, ({ skillId, action }: Change) => ({
    action: action === "approve" ? "add" : "remove",
    skillId,
  }));
}
/** Adds a graph or custom skill to the gap. */
export const useAddGapSkill = () =>
  useApproved(useGapWrite(addSkill), (skill: GapSkillAdd) => ({ action: "add", ...skill }));
/** POST /api/v1/users/{user_id}/paths: builds the path from the approved gap (at most one LLM call). */
export const useGeneratePath = () => useJourneyPost("/paths");
