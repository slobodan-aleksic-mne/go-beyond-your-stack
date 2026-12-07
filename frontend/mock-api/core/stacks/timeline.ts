// Mock only. Path's timeline for a stack path: the skills the user already has that lead to it
// (graph ancestors from the skill tree, and the plan's own skills learned on an earlier path),
// root first, then the path's steps and the capstone. Generic: it reads the tree's own links.
import type { SkillTree, TimelineItem } from "@/types";

import type { StackSpec, StepState } from "./spec";

const GROUP = { 1: "Tier 1", 2: "Tier 2", 3: "Capstone" } as const;

/** The known skills before the path: every "have" node a step's line comes from (and theirs),
 * plus the plan's skills the user already has, ordered by depth, then by the plan. */
function before(spec: StackSpec, states: StepState[], tree: SkillTree) {
  const have = new Map(tree.nodes.filter((n) => n.state === "have").map((n) => [n.id, n]));
  const picked = new Set<string>();
  const visit = (id: string) => {
    for (const e of tree.edges)
      if (e.to === id && have.has(e.from) && !picked.has(e.from)) {
        picked.add(e.from);
        visit(e.from);
      }
  };
  states.forEach((x) => visit(x.step.id));
  for (const k of spec.known ?? [])
    if (have.has(k.id) && !picked.has(k.id)) {
      picked.add(k.id);
      visit(k.id);
    }
  const depth = (id: string, seen = new Set<string>()): number => {
    const ups = tree.edges.filter((e) => e.to === id && picked.has(e.from) && !seen.has(e.from));
    return ups.length ? 1 + Math.max(...ups.map((e) => depth(e.from, new Set([...seen, id])))) : 0;
  };
  const plan = (id: string) => {
    const i = (spec.known ?? []).findIndex((k) => k.id === id);
    return i < 0 ? -1 : i;
  };
  return [...picked]
    .sort((a, b) => depth(a) - depth(b) || plan(a) - plan(b))
    .flatMap((id) => have.get(id) ?? []);
}

export function timelineOf(spec: StackSpec, states: StepState[], tree: SkillTree): TimelineItem[] {
  const known = before(spec, states, tree).map((n): TimelineItem => ({
    id: n.id,
    name: n.name,
    caption: n.caption.includes("you have it") ? "You have it" : "Learned before",
    state: "known",
    group: "You have",
    isStep: false,
  }));
  const steps = states.map((x): TimelineItem => ({
    id: x.step.id,
    name: x.step.tier === 3 ? x.step.name : x.step.short,
    caption:
      x.status === "done"
        ? "Done"
        : x.status === "locked"
          ? x.step.hours
            ? `${x.step.hours} h`
            : "Last"
          : x.step.hours
            ? `Now · ${x.step.hours} h`
            : "Now",
    state:
      x.step.tier === 3 && x.status !== "done"
        ? "goal"
        : x.status === "done"
          ? "done"
          : x.status === "locked"
            ? "locked"
            : "current",
    group: GROUP[x.step.tier],
    isStep: true,
  }));
  return [...known, ...steps];
}
