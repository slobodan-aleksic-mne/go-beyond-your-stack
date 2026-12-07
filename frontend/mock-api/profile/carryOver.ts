// Mock only. The goal card's carry-over from a demo snapshot, fitted to the signed-in profile.
import type { GoalCard } from "@/types";

import { scenario } from "../core/scenario";
import { HOME_NAMES } from "../core/stacks/spec";

const NOTHING_CARRIES =
  "Nothing carries over yet: add the skills you have on this page to see your head start.";

/** The snapshot's "from → to" pairs, kept only where the profile has the "from" skill. */
export function ownCarryOver(c: GoalCard["carryOver"]): GoalCard["carryOver"] {
  const have = new Set(scenario().skills.map((s) => s.name.toLowerCase()));
  const items = c.items.filter((i) => have.has(i.from.toLowerCase()));
  // A sentence that names home skills (e.g. "Your Python and Django carry over") needs one of them.
  const named = Object.values(HOME_NAMES).filter((n) => n && c.text?.includes(n));
  if (named.length && !named.some((n) => n && have.has(n.toLowerCase())))
    return { headStart: null, items: [], text: NOTHING_CARRIES };
  if (items.length === c.items.length) return c;
  return items.length ? { ...c, items } : { headStart: null, items: [], text: NOTHING_CARRIES };
}
