// Mock only. Where a skill added to the gap goes, by the skill graph (the Rust API does the same
// from its edges): a language starts fresh in Tier 1 and needs nothing; anything else builds on
// its nearest graph parent in the plan (PHP → Laravel), or is ready at once when the user has
// that parent; only a skill with no parent in the graph goes after the plan's basics.
import { PARENT_OF, TIER_SKILL } from "../skillGraph";

const LANGUAGES = new Set(Object.values(TIER_SKILL));

export type Placement = { tier: 1 | 2; needs: string[] };

export function placeAdded(
  id: string,
  inPlan: Set<string>,
  have: Set<string>,
  basics: string[],
): Placement {
  if (LANGUAGES.has(id)) return { tier: 1, needs: [] };
  // The graph is a tree; the depth cap only guards against a broken seed.
  for (let p = PARENT_OF[id], depth = 0; p && depth < 12; p = PARENT_OF[p], depth++) {
    if (inPlan.has(p)) return { tier: 2, needs: [p] };
    if (have.has(p)) return { tier: 2, needs: [] };
  }
  return { tier: 2, needs: basics };
}

/** A custom skill: after the prerequisites its accepted draft names that are in the plan; ready
 * at once when the user has them all; after the basics when the draft names none. */
export function placeCustom(
  prerequisites: string[],
  inPlan: Set<string>,
  have: Set<string>,
  basics: string[],
): Placement {
  const needs = prerequisites.filter((p) => inPlan.has(p));
  if (needs.length) return { tier: 2, needs };
  if (prerequisites.length && prerequisites.every((p) => have.has(p)))
    return { tier: 2, needs: [] };
  return { tier: 2, needs: basics };
}
