// Mock endpoints for role and project goals: the user's choices are stored as one letter per
// item (custom skills as a list); the order, reasons and tree are precomputed per skill set.
import { llmMode, snapshot } from "../core/mode";
import { scenario } from "../core/scenario";
import type { ContentSource, ReviewGap, ReviewItem, ReviewStatus } from "@/types";

import project from "./mocks/review-project.json";
import role from "./mocks/review-role.json";
import { draftOf } from "./customDraft";
import { treeOf, type RawTree } from "./reviewTree";

export type Kind = "project" | "role";
type StoredItem = Omit<ReviewItem, "status" | "priority" | "kind"> & {
  kind: ReviewItem["kind"] | "addable";
};
type ReviewData = Pick<ReviewGap, "notice" | "listTitle"> & {
  quest: { chip: string; title?: string; text: string };
  items: StoredItem[];
  tree: RawTree;
  initial: string;
  priority: {
    orders: Record<string, string[]>;
    reasons: Record<string, string>;
    short: Record<string, string>;
    labels: string[];
    source: ContentSource;
    note: string;
  };
};

const lists = { project, role } as unknown as Record<Kind, Record<"ok" | "failing", ReviewData>>;
// S suggested, A approved, R rejected, G graph skill in the gap, X removed, N not added, U added.
const toStatus: Record<string, ReviewStatus> = {
  S: "suggested",
  A: "approved",
  R: "rejected",
  G: "in_gap",
  X: "removed",
  U: "in_gap",
};
export const toLetter: Record<string, Record<string, string>> = {
  approve: { S: "A", R: "A" },
  reject: { S: "R", A: "R" },
  undo: { A: "S", R: "S", X: "G" },
  remove: { G: "X", A: "R", U: "N" },
  add: { N: "U" },
};
const CUSTOM_NOTE = "Custom skill: saved to your graph; the AI estimates its hours with the path.";

export function current(kind: Kind) {
  const mode = llmMode();
  const data = lists[kind][mode];
  const key = `${kind}:${mode}`;
  const saved = scenario().review[key];
  // A session saved with an older list starts from the list's initial state.
  const letters = saved?.length === data.items.length ? saved : data.initial;
  return { data, key, letters, custom: scenario().reviewCustom[kind] ?? [] };
}

/** GET /api/v1/users/{user_id}/gap-items for a role or project goal. */
export function reviewGap(kind: Kind): ReviewGap {
  const { data, letters, custom } = current(kind);
  const p = data.priority;
  const fromGraph = data.items.flatMap((it, i) => {
    const l = letters.charAt(i);
    const kind = it.kind === "suggestion" ? ("suggestion" as const) : ("graph" as const);
    return l === "N" ? [] : [{ ...it, kind, status: snapshot(toStatus, l) }];
  });
  const customs = custom.map((c) => ({
    skillId: c.skillId,
    name: c.name,
    hours: 0,
    note: draftOf(c.draftId)?.description ?? CUSTOM_NOTE,
    source: "user" as const,
    kind: "suggestion" as const,
    status: snapshot(toStatus, c.letter),
  }));
  const counts = (it: { status: ReviewStatus }) =>
    it.status === "in_gap" || it.status === "approved";
  const seq =
    p.orders[
      fromGraph
        .filter(counts)
        .map((it) => it.skillId)
        .join(",")
    ] ?? [];
  const items: ReviewItem[] = [...fromGraph, ...customs].map((it) => {
    const n = seq.indexOf(it.skillId);
    return {
      ...it,
      priority:
        n < 0
          ? null
          : { rank: n + 1, label: p.labels[n] ?? "", reason: p.reasons[it.skillId] ?? "" },
    };
  });
  const inGap = items.filter(counts);
  const n = inGap.length;
  const hours = inGap.reduce((sum, it) => sum + it.hours, 0);
  const review = items.filter((it) => it.status === "suggested").length;
  const what = kind === "project" ? "approved" : "in the gap";
  const used = kind === "project" ? `${n} approved skill` : `${n} skill`;
  return {
    mode: "review",
    goalType: kind,
    quest: {
      ...data.quest,
      chip:
        kind === "project" ? `${data.quest.chip} · built with Elixir / Phoenix` : data.quest.chip,
      title: kind === "project" ? scenario().projectText : (data.quest.title ?? ""),
    },
    notice: data.notice,
    tree: treeOf(data.tree, items, new Map(scenario().skills.map((s) => [s.skillId, s.level]))),
    listTitle: data.listTitle,
    order: seq.length
      ? { text: seq.map((id) => p.short[id]).join(" → "), source: p.source, note: p.note }
      : null,
    items,
    counts: `${n} ${what} · ${review} to review`,
    footer: n
      ? `The path uses the ${used}${n === 1 ? "" : "s"}${kind === "role" ? " in the gap" : ""} (${hours} h). You can review the rest later.`
      : `${kind === "project" ? "Approve" : "Add"} at least one skill to build a path.`,
    canGenerate: n > 0,
    addable: reviewAddable(kind),
  };
}

/** Graph skills this list can still take: GET /api/skills?for=gap. */
export function reviewAddable(kind: Kind): { skillId: string; name: string }[] {
  const { data, letters } = current(kind);
  return data.items.filter((_, i) => letters.charAt(i) === "N");
}
