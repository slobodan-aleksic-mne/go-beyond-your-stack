import {
  useMutation,
  useQuery,
  useQueryClient,
  type MutateOptions,
  type UseMutationResult,
} from "@tanstack/react-query";
import { useSearchParams } from "react-router";

import { query, request, send, userUrl } from "@/api/client";
import { journeyKeys, keys } from "@/api/keys";
import { useJourneyPost } from "@/api/useJourneyPost";
import { usePageUser } from "@/hooks/usePageUser";
import type {
  CustomSkillDraft,
  CustomSkillDraftRequest,
  GapSkillAdd,
  GapView,
  LearnTarget,
  OptionPageOf,
  PathChange,
  SkillOption,
} from "@/types";

import { useApproval } from "./components/GapApproval";

export type GapAction = "approve" | "reject" | "undo" | "remove" | "add";

/** GET /api/v1/users/{user_id}/gap-items: tree, cards and quest for a stack goal; a review list
 * for a role or project. */
const fetchGap = (userId: string, target: string | undefined) =>
  request<GapView>(userUrl(userId, `/gap-items${query({ for: target })}`));

/** "/gap?for=project:<id>": the role or project Experience → "Learn a skill" opened the gap for. */
export function useLearnTarget(): LearnTarget | null {
  const [params] = useSearchParams();
  const [kind, ...rest] = (params.get("for") ?? "").split(":");
  const id = rest.join(":");
  return (kind === "role" || kind === "project" || kind === "stack") && id ? { kind, id } : null;
}

const targetParam = (t: LearnTarget | null) => (t ? `${t.kind}:${t.id}` : undefined);

/** The review actions as the status each sets (PATCH …/gap-items/{item_id} { status }). */
const STATUS = { approve: "approved", reject: "rejected", undo: "suggested" } as const;

/** POST …/gap-items, DELETE …/gap-items/{item_id}, PATCH …/gap-items/{item_id} { status }.
 * A change that saves a new path version answers with its confirmation text. */
function change(userId: string, { skillId, action }: { skillId: string; action: GapAction }) {
  const item = userUrl(userId, `/gap-items/${encodeURIComponent(skillId)}`);
  const [url, init] =
    action === "add"
      ? [userUrl(userId, "/gap-items"), send("POST", { skillId })]
      : action === "remove"
        ? [item, send("DELETE")]
        : [item, send("PATCH", { status: STATUS[action] })];
  return request<{ message?: string } | undefined>(url, init).then((r) => r?.message);
}

/** POST …/gap-items with a graph skill, or a custom one with the draft the user accepted. */
const addSkill = (userId: string, skill: GapSkillAdd) =>
  request<{ message: string }>(userUrl(userId, "/gap-items"), send("POST", skill)).then(
    (r) => r.message,
  );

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

export function useGap(userId: string) {
  const target = targetParam(useLearnTarget());
  return useQuery({
    queryKey: [...keys.gap(userId), target ?? ""],
    queryFn: () => fetchGap(userId, target),
  });
}

export function useGapSkillSearch(query: string) {
  const { userId } = usePageUser();
  return useQuery({
    queryKey: keys.skillSearch("gap", query),
    queryFn: () => searchGapSkills(userId, query),
    enabled: query.trim().length > 0,
    placeholderData: (previous) => previous,
  });
}

function useGapWrite<T, R>(fn: (userId: string, input: T) => Promise<R>) {
  const client = useQueryClient();
  const { userId } = usePageUser();
  return useMutation({
    mutationFn: (input: T) => fn(userId, input),
    onSuccess: () => journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey })),
  });
}

type PreviewRequest =
  ({ action: "add" } & GapSkillAdd) | { action: "add" | "remove"; skillId: string; name?: string };

/** POST …/gap-previews: what an add or remove would do to the built path (no writes); null when
 * no path is built yet, so the edit needs no approval. */
const previewChange = (userId: string, body: PreviewRequest) =>
  request<PathChange | null>(userUrl(userId, "/gap-previews"), send("POST", body));

/** On the Gap page, an add or remove on a built path is shown first and saved only once the
 * user approves it. If the preview fails, the write runs and reports its own error. */
function useApproved<T, R>(
  m: UseMutationResult<R, Error, T>,
  toPreview: (input: T) => PreviewRequest | null,
) {
  const ask = useApproval();
  const { userId } = usePageUser();
  const mutate = (input: T, options?: MutateOptions<R, Error, T>) => {
    const body = ask ? toPreview(input) : null;
    if (!ask || !body) return m.mutate(input, options);
    previewChange(userId, body)
      .then((p) => (p ? ask(p, () => m.mutate(input, options)) : m.mutate(input, options)))
      .catch(() => m.mutate(input, options));
  };
  return { ...m, mutate };
}

export function useGapChange() {
  const m = useGapWrite(change);
  return useApproved(m, ({ skillId, action }: { skillId: string; action: GapAction }) =>
    action === "add" || action === "remove" ? { action, skillId } : null,
  );
}
/** Adds to the gap; opened from Experience, the skill is also learned for that role or project. */
export function useAddGapSkill() {
  const target = useLearnTarget();
  const m = useGapWrite((userId: string, skill: GapSkillAdd) =>
    addSkill(userId, target ? { ...skill, learnFor: target } : skill),
  );
  return useApproved(m, (skill: GapSkillAdd) => ({
    action: "add" as const,
    ...(target ? { ...skill, learnFor: target } : skill),
  }));
}
/** "Approve all": one PATCH …/gap-items/{item_id} { status: "approved" } per suggestion (each is
 * idempotent; the path is not built yet, so no replans). */
export const useApproveAll = () =>
  useGapWrite((userId: string, skillIds: string[]) =>
    Promise.all(skillIds.map((skillId) => change(userId, { skillId, action: "approve" }))),
  );
/** POST /api/v1/users/{user_id}/paths: builds the path from the approved gap (at most one LLM call). */
export const useGeneratePath = () => useJourneyPost("/paths");
