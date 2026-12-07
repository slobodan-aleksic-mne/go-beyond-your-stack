// Mock only: the role or project skill tree for the current item statuses. Picks the precomputed
// node per item (suggested ones dashed, rejected or removed ones left out); nothing is laid out here.
import type { ReviewItem, SkillTree, SkillTreeNode } from "@/types";

import { withHomeColumns } from "../core/homeColumns";

type RawNode = Omit<SkillTreeNode, "needs" | "unlocks">;
export type RawTree = {
  columns: SkillTree["columns"];
  rows: number;
  base: RawNode[];
  variants: Record<string, { in_gap: RawNode; suggested: RawNode }>;
  edges: SkillTree["edges"];
};

export /** The precomputed node per item and status: suggested ones dashed, rejected or removed ones left out. */
function treeOf(raw: RawTree, items: ReviewItem[], levels: Map<string, number>): SkillTree {
  const shown = items.flatMap((it) => {
    const v = raw.variants[it.skillId];
    if (!v || it.status === "rejected" || it.status === "removed") return [];
    return [it.status === "suggested" ? v.suggested : v.in_gap];
  });
  // "Your stack" shows only the skills on the user's profile, at their level.
  const base = raw.base.flatMap((n) => {
    if (n.state !== "have") return [n];
    const level = levels.get(n.id);
    return level ? [{ ...n, caption: `Lv ${level} · carries over` }] : [];
  });
  const nodes = [...base, ...shown];
  const state = new Map(nodes.map((n) => [n.id, n.state]));
  const edges = raw.edges
    .filter((e) => state.has(e.from) && state.has(e.to))
    .map((e) =>
      state.get(e.from) === "suggested" || state.get(e.to) === "suggested"
        ? { ...e, kind: "suggested" as const }
        : e,
    );
  return withHomeColumns({
    columns: raw.columns,
    rows: raw.rows,
    edges,
    nodes: nodes.map((n) => ({
      ...n,
      needs: edges.filter((e) => e.to === n.id).map((e) => e.from),
      unlocks: edges.filter((e) => e.from === n.id).map((e) => e.to),
    })),
  });
}
