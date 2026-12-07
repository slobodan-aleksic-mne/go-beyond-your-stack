// Mock only. GET …/skill-options?for=gap&q=: the skills "Add skill to gap" can offer for the active goal.
// The goal's few suggestions; typing searches the whole graph. Each shows its missing parents,
// which the add puts in first.
import type { SkillOption } from "@/types";

import { mockRead } from "../core/mode";
import { customOption, graphHits, withChain } from "../core/skillSearch";
import { scenario } from "../core/scenario";
import { specOf } from "../core/stacks/edits";
import { knownBefore } from "../core/stacks/owned";
import { elixirSpec } from "../core/stacks/spec";
import { activeStack, addableOf, stackGapNow } from "../core/stacks/session";
import { reviewAddable } from "./review";
import { elixirOnEngine } from "./elixirEngine";
import { stackGap } from "./stack";
import { isGraphStack } from "./stackEdits";

/** The goal's own suggestions: Elixir's demo list, a role or project review, or a stack's extras. */
function goalAddable(goal: string) {
  if (goal === "elixir" && !elixirOnEngine()) return stackGap().addable;
  if ((goal === "project" || goal === "role") && activeStack()?.key !== goal)
    return reviewAddable(goal);
  // A finished path still offers its graph skills: learning for a role or project extends it.
  return stackGapNow(goal)?.addable.length ? (stackGapNow(goal)?.addable ?? []) : addableOf(goal);
}

/** GET …/skill-options?for=gap&q=: the goal's suggestions, graph matches for typed text ("Python / Django"),
 * then "add as custom". */
export function searchGapSkills(query: string): Promise<SkillOption[]> {
  return mockRead(() => {
    const goal = scenario().goal;
    const q = query.trim().toLowerCase();
    const own = goalAddable(goal).filter((a) => a.name.toLowerCase().includes(q));
    const have = new Set([
      ...knownBefore(goal),
      ...((specOf(goal) ?? (goal === "elixir" ? elixirSpec : undefined))?.skills ?? []).flatMap(
        (s) => [s.id, s.short.toLowerCase()],
      ),
    ]);
    // Typing searches the whole graph, like every skill search (only where adds accept it).
    // A built Elixir demo path takes any skill too: the add moves it onto the stack engine.
    const demoBuilt = goal === "elixir" && scenario().pathGenerated;
    const wide = isGraphStack(goal) || activeStack()?.key === goal || demoBuilt;
    // What the user has or the path holds is still listed, greyed out with the reason.
    const inPath = (specOf(goal) ?? (goal === "elixir" ? elixirSpec : undefined))?.skills ?? [];
    const taken = new Map<string, string>([
      ...inPath.flatMap((s) =>
        [s.id, s.short.toLowerCase()].map((k) => [k, "In your path"] as const),
      ),
      ...[...knownBefore(goal)].map((k) => [k, "You have it"] as const),
    ]);
    const exclude = new Set(own.map((a) => a.name.toLowerCase()));
    const suggested = own.map((s) => withChain({ ...s, category: "From the graph" }, have));
    const hits = [...suggested, ...(wide ? graphHits(query, { exclude, have, taken }) : [])].slice(
      0,
      6,
    );
    return [...hits, ...customOption(query, [...suggested, ...hits])];
  }, 120);
}
