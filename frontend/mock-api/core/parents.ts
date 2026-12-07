// Mock only. A child skill is never held without its parent (Django needs Python): adding a
// framework or tool to the profile also adds its language, at the child's level and years.
import type { UserSkill } from "@/types";

import { graphCategory } from "./graphCategory";
import { GRAPH_NAME, PARENT_OF } from "./skillGraph";
import { scenario } from "./scenario";

const NAMES = GRAPH_NAME;

/** The missing ancestors of a skill, outermost first (Express → JavaScript, Node.js). */
export function missingChain(skillId: string, have: Set<string>): string[] {
  const chain: string[] = [];
  for (let p = PARENT_OF[skillId]; p && !have.has(p) && !chain.includes(p); p = PARENT_OF[p])
    chain.unshift(p);
  return chain;
}

/** The skills plus every missing ancestor, each right before its first child. */
export function withParents(skills: UserSkill[]): UserSkill[] {
  const have = new Set(skills.map((s) => s.skillId));
  const out: UserSkill[] = [];
  for (const s of skills) {
    for (const id of missingChain(s.skillId, have)) {
      have.add(id);
      const name = NAMES[id] ?? id;
      out.push({ ...s, skillId: id, name, category: graphCategory(id), source: "profile" });
    }
    out.push(s);
  }
  return out;
}

/** The missing ancestors of a skill as options, outermost first (Django → Python). */
export const missingParents = (skillId: string, owned: Set<string>) =>
  missingChain(skillId, owned).map((id) => ({
    skillId: id,
    name: NAMES[id] ?? id,
    category: graphCategory(id),
  }));

/** The skill with all its ancestors, owned or not, for a search row: "TypeScript / Angular". */
export function chainLabel(skillId: string, name: string): string {
  const up: string[] = [];
  for (let p = PARENT_OF[skillId]; p && !up.includes(p); p = PARENT_OF[p]) up.unshift(p);
  return [...up.map((id) => NAMES[id] ?? id), name].join(" / ");
}

/** Gap add: puts the skill's missing ancestors in first; " · Python added first" or "". */
export function addParentFirst(skillId: string, add: (id: string) => unknown): string {
  const chain = missingChain(skillId, new Set(scenario().skills.map((s) => s.skillId)));
  const added = chain.filter((id) => {
    try {
      add(id);
      return true;
    } catch {
      return false; // already in the gap, or not in this goal's graph
    }
  });
  return added.length ? ` · ${added.map((id) => NAMES[id] ?? id).join(", ")} added first` : "";
}

/** How many of the skill's ancestors are in the list: Django under Python is 1 (for indenting). */
export function depthIn(skillId: string, ids: Set<string>): number {
  let n = 0;
  for (let p = PARENT_OF[skillId]; p && n < 5; p = PARENT_OF[p]) if (ids.has(p)) n += 1;
  return n;
}

/** Role and project links: a child brings its missing ancestors, each linked right before it,
 * at the child's level (Django → Python, Django). */
export function linksWithParents<T extends { skillId: string; name: string; level?: number }>(
  links: T[],
): T[] {
  const have = new Set(links.map((l) => l.skillId));
  return links.flatMap((l) => {
    const chain = missingChain(l.skillId, have);
    chain.forEach((id) => have.add(id));
    return [...chain.map((id) => ({ ...l, skillId: id, name: NAMES[id] ?? id })), l];
  });
}

/** The skills in the list that build on this one, at any depth (Python → Django, FastAPI). */
export function descendantsIn(skillId: string, ids: string[]): string[] {
  return ids.filter((id) => {
    for (let p = PARENT_OF[id], n = 0; p && n < 6; p = PARENT_OF[p], n += 1)
      if (p === skillId) return true;
    return false;
  });
}
