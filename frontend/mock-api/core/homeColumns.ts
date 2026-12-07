// Mock only. The skill tree's left side as two columns: "Your language" (the home language, a
// root of the skill graph) and "Your frameworks & tools" (skills under it, e.g. Django). A parent
// is learned before its children, so each parent → child pair gets a prerequisite edge.
import type { SkillTree } from "@/types";

import { TIER_SKILL } from "./skillGraph";
import { nearestIn, withoutEmptyColumns } from "./treeLinks";

/** The "Your language" column: the languages of STACK_TIERS.md's 16 rows, as skill ids. */
const LANGUAGES = new Set(Object.values(TIER_SKILL));

/** Splits column 0 ("Your stack") into language and frameworks & tools; other columns move right.
 * An empty one is left out (no home stack: the tree starts at Tier 1), for every goal. */
export function withHomeColumns(tree: SkillTree): SkillTree {
  const home = tree.nodes.filter((n) => n.column === 0);
  const langs = home.filter((n) => LANGUAGES.has(n.id));
  const tools = home.filter((n) => !LANGUAGES.has(n.id));
  const ids = new Set(home.map((n) => n.id));
  // A language linked straight to a step crosses the tools column: start the tools one row
  // lower so that line has its own lane and never seems to come from a framework.
  const langIds = new Set(langs.map((n) => n.id));
  const crosses = tree.edges.some((e) => langIds.has(e.from) && !ids.has(e.to));
  const skip = crosses && tools.length > 0 ? 1 : 0;
  const leftColumns = [
    ...(langs.length ? [{ id: "language", title: "Your language" }] : []),
    ...(tools.length ? [{ id: "tools", title: "Your frameworks & tools" }] : []),
  ];
  const toolColumn = langs.length ? 1 : 0;
  const place = new Map<string, { column: number; row: number }>([
    ...langs.map((n, row): [string, { column: number; row: number }] => [n.id, { column: 0, row }]),
    ...tools.map((n, row): [string, { column: number; row: number }] => [
      n.id,
      { column: toolColumn, row: row + skip },
    ]),
  ]);
  // Each skill on the left under its nearest shown graph ancestor: JavaScript → TypeScript →
  // Angular, Python → Django (languages too, when one is under another in the graph).
  const parentEdges = home.flatMap((n) => {
    const parent = nearestIn(n.id, ids);
    return parent ? [{ from: parent, to: n.id, kind: "prerequisite" as const }] : [];
  });
  const key = (e: { from: string; to: string }) => `${e.from}>${e.to}`;
  const drawn = new Set(parentEdges.map(key));
  const edges = [...parentEdges, ...tree.edges.filter((e) => !drawn.has(key(e)))];
  return withoutEmptyColumns({
    columns: [...leftColumns, ...tree.columns.slice(1)],
    rows: Math.max(tree.rows, tools.length + skip),
    edges,
    nodes: tree.nodes.map((n) => {
      const p = place.get(n.id);
      const moved = p ? { ...n, ...p } : { ...n, column: n.column - 1 + leftColumns.length };
      return {
        ...moved,
        needs: [
          ...new Set([...n.needs, ...parentEdges.filter((e) => e.to === n.id).map((e) => e.from)]),
        ],
        unlocks: [
          ...new Set([
            ...n.unlocks,
            ...parentEdges.filter((e) => e.from === n.id).map((e) => e.to),
          ]),
        ],
      };
    }),
  });
}
