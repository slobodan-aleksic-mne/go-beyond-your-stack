// Mock only. "Common for <home> developers": quick-add skills from the user's home stack's part
// of the skill graph, nearest first: the stack's own skills and their parents, what builds on each
// of them (Angular → TypeScript → JavaScript: Jest, Cypress, Node.js), then tools everyone uses.
import type { SkillOption } from "@/types";

import { graphCategory } from "./graphCategory";
import { chainOf } from "./homeChains";
import { homeStackOf } from "./homeStack";
import { missingParents } from "./parents";
import { GRAPH_NAME, MINOR, PARENT_OF } from "./skillGraph";

const COMMON = ["git", "docker", "postgresql", "rest-api"];

const childrenOf = (id: string) =>
  Object.entries(PARENT_OF)
    .filter(([, p]) => p === id)
    .map(([c]) => c)
    .sort((a, b) => (GRAPH_NAME[a] ?? a).localeCompare(GRAPH_NAME[b] ?? b));

/** Up to `max` graph skills the user does not have yet, each with its missing parents. */
export function homeQuickAdd(homeStack: string, owned: Set<string>, max = 4): SkillOption[] {
  const chain = chainOf(homeStackOf(homeStack))?.ids ?? [];
  // The chain and the graph's parents above it (TypeScript sits under JavaScript), deepest first.
  const above: string[] = [];
  for (let p = PARENT_OF[chain[0] ?? ""]; p && !above.includes(p); p = PARENT_OF[p]) above.push(p);
  const line = [...[...chain].reverse(), ...above];
  const near = [...chain, ...above, ...line.flatMap(childrenOf), ...COMMON];
  const ids = [...new Set(near)]
    .filter((id) => !owned.has(id) && !MINOR.has(id) && GRAPH_NAME[id])
    .slice(0, max);
  return ids.map((id) => ({
    skillId: id,
    name: GRAPH_NAME[id] ?? id,
    category: graphCategory(id),
    parents: missingParents(id, owned),
  }));
}
