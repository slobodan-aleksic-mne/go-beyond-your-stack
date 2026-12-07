// Mock only. Graph links the skill tree draws besides the plan's own prerequisites, for any stack:
// each skill on the left hangs under its nearest shown graph ancestor (JavaScript → TypeScript →
// Angular), and a step whose prerequisites the user already has is fed by its nearest known graph
// ancestor (JavaScript → Node.js). Columns with no skills are left out.
import type { SkillTree, SkillTreeNode } from "@/types";

import { PARENT_OF } from "./skillGraph";

type Edge = SkillTree["edges"][number];

/** A plan's own steps outside the graph ("javascript-tooling", its capstone) belong to their
 * language. */
const parentOf = (id: string) => PARENT_OF[id] ?? /^(.+)-(tooling|testing|capstone)$/.exec(id)?.[1];

/** The closest graph ancestor of `id` that is in `among` (the graph is a tree; capped depth). */
export function nearestIn(id: string, among: Set<string>): string | null {
  for (let p = parentOf(id), d = 0; p && d < 12; p = parentOf(p), d++) if (among.has(p)) return p;
  return null;
}

type FedStep = { id: string; tier: number; needs: string[]; knownNeeds?: string[] };
const needs = (from: string, to: string): Edge => ({ from, to, kind: "prerequisite" });

/** Lines for what the user already has, for any plan; all are real prerequisites (solid). Known
 * skills keep the links they had in the plan (PHP syntax → Composer). A step whose prerequisites
 * left the plan hangs under its nearest known graph ancestor when the graph has it (JavaScript →
 * Node.js, as skills.json nests it), else under those prerequisites (Composer → Laravel routing). A
 * capstone left with nothing to learn before it hangs under the known skills nothing builds on. */
export function feedsOf(steps: FedStep[], left: Set<string>, known: Edge[], tree: Edge[]): Edge[] {
  const out = known.filter((e) => left.has(e.from) && left.has(e.to));
  for (const s of steps.filter((x) => x.needs.length === 0)) {
    // The graph decides for a skill it has (JavaScript → Node.js); a plan's own step (Laravel
    // routing) follows the plan's prerequisites the user has, then its language.
    const graphUp = PARENT_OF[s.id] ? nearestIn(s.id, left) : null;
    const exact = (s.knownNeeds ?? []).filter((n) => left.has(n));
    const up = nearestIn(s.id, left);
    if (graphUp) out.push(needs(graphUp, s.id));
    else if (exact.length) out.push(...exact.map((from) => needs(from, s.id)));
    else if (up) out.push(needs(up, s.id));
    else if (s.tier === 3) {
      // A left skill with a shown child (graph or plan link) is not a leaf.
      const parents = new Set([
        ...[...tree, ...out].filter((e) => left.has(e.to)).map((e) => e.from),
        ...[...left].flatMap((id) => nearestIn(id, left) ?? []),
      ]);
      out.push(...[...left].filter((id) => !parents.has(id)).map((from) => needs(from, s.id)));
    }
  }
  return out;
}

/** Adds edges (once each) and keeps every node's needs and unlocks in step with them. */
export function withEdges(tree: SkillTree, extra: Edge[]): SkillTree {
  const seen = new Set(tree.edges.map((e) => `${e.from}>${e.to}`));
  const added = extra.filter(
    (e) => !seen.has(`${e.from}>${e.to}`) && seen.add(`${e.from}>${e.to}`),
  );
  const link = (n: SkillTreeNode): SkillTreeNode => ({
    ...n,
    needs: [...new Set([...n.needs, ...added.filter((e) => e.to === n.id).map((e) => e.from)])],
    unlocks: [...new Set([...n.unlocks, ...added.filter((e) => e.from === n.id).map((e) => e.to)])],
  });
  return { ...tree, edges: [...added, ...tree.edges], nodes: tree.nodes.map(link) };
}

/** Leaves out columns with no skills (the goal column always stays) and renumbers the rest. */
export function withoutEmptyColumns(tree: SkillTree): SkillTree {
  const used = new Set(tree.nodes.map((n) => n.column));
  const keep = tree.columns.flatMap((c, i) => (used.has(i) || c.id === "goal" ? [i] : []));
  if (keep.length === tree.columns.length) return tree;
  return {
    ...tree,
    columns: keep.flatMap((i) => tree.columns[i] ?? []),
    nodes: tree.nodes.map((n) => ({ ...n, column: keep.indexOf(n.column) })),
  };
}
