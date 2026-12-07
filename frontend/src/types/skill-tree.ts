export type SkillTreeNodeState =
  "have" | "done" | "in_progress" | "partly" | "ready" | "locked" | "in_gap" | "suggested" | "goal";

/** One node; the API places it (column, row) and decides its state and caption. */
export type SkillTreeNode = {
  id: string;
  name: string;
  caption: string;
  state: SkillTreeNodeState;
  column: number;
  row: number;
  needs: string[];
  unlocks: string[];
};

export type SkillTree = {
  columns: { id: string; title: string }[];
  rows: number;
  nodes: SkillTreeNode[];
  edges: { from: string; to: string; kind: "carries_over" | "prerequisite" | "suggested" }[];
};
