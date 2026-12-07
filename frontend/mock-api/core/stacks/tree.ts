// Mock only. The gap's skill tree for a stack goal: the user's skills that carry over, then
// Tier 1, Tier 2 and the capstone, placed in columns and rows as the API places them.
import type { SkillTree, SkillTreeNode } from "@/types";

import { chainOf } from "../homeChains";
import { withHomeColumns } from "../homeColumns";
import { feedsOf, nearestIn, withEdges } from "../treeLinks";
import { homeStackOf } from "../homeStack";
import { scenario } from "../scenario";
import { GRAPH_NAME, TIER_SKILL } from "../skillGraph";

const LANGUAGES = new Set(Object.values(TIER_SKILL));
import { HOME_NAMES, type StackSpec, type StepState } from "./spec";

const COLUMNS = [
  { id: "stack", title: "Your stack" },
  { id: "tier1", title: "Tier 1 · Foundations" },
  { id: "tier2", title: "Tier 2 · Core" },
  { id: "goal", title: "Goal" },
];

function nodeOf(
  x: StepState,
  built: boolean,
  number: number,
  doneIds: Set<string>,
): Pick<SkillTreeNode, "state" | "caption"> {
  const { step, status } = x;
  const xp = `+${step.xp} XP`;
  if (step.tier === 3)
    return { state: "goal", caption: status === "done" ? "Shipped" : "Boss · capstone" };
  if (status === "done") return { state: "done", caption: `Done · ${step.xp} XP` };
  if (built && status !== "locked") return { state: "in_progress", caption: "In progress" };
  if (!built && step.skill && step.skill.base > 0)
    return { state: "partly", caption: `Partly known · ${xp}` };
  if (!built && step.needs.length === 0) return { state: "ready", caption: `Ready · ${xp}` };
  // Nothing it needs is open: it only waits its turn in the path, so say that, not "Locked".
  if (built && step.needs.every((n) => doneIds.has(n)))
    return { state: "locked", caption: `Waiting · step ${number} · ${xp}` };
  return { state: "locked", caption: `Locked · ${xp}` };
}

export function stackTree(
  spec: StackSpec,
  states: StepState[],
  built: boolean,
  levels: Map<string, number>,
): SkillTree {
  const homes = [...new Set(spec.skills.flatMap((s) => (s.home ? [s.home] : [])))];
  const unlocksOf = (id: string) =>
    states.filter((x) => x.step.needs.includes(id)).map((x) => x.step.id);
  // The user's own home stack shows on the left even when none of it carries over to this goal.
  const own = (chainOf(homeStackOf(scenario().user?.homeStack))?.ids ?? []).filter(
    (id) => levels.has(id) && !homes.includes(id),
  );
  const ownNodes = own.map((id, i): SkillTreeNode => ({
    id,
    name: GRAPH_NAME[id] ?? id,
    caption: `Level ${levels.get(id)} · your stack`,
    state: "have",
    column: 0,
    row: homes.length + i,
    needs: [],
    unlocks: [],
  }));
  // Skills already learned on another path (Modern PHP before Laravel): known, so not in the gap.
  const known = (spec.known ?? []).filter((k) => !homes.includes(k.id) && !own.includes(k.id));
  // Without carry-over, the language the plan builds on leads into its first steps.
  const roots = homes.length
    ? []
    : states.filter((x) => x.step.tier === 1 && x.step.needs.length === 0).map((x) => x.step.id);
  const lang = known.find((k) => LANGUAGES.has(k.id))?.id;
  // The user's frameworks and tools under that language (Flask, FastAPI under Python).
  const shown = new Set([
    ...homes,
    ...own,
    ...known.map((k) => k.id),
    ...states.map((x) => x.step.id),
  ]);
  const tools = lang
    ? [...levels.keys()].filter((id) => !shown.has(id) && nearestIn(id, new Set([lang])) === lang)
    : [];
  const knownNodes = [...known, ...tools.map((id) => ({ id, name: GRAPH_NAME[id] ?? id }))].map(
    (k, i): SkillTreeNode => ({
      id: k.id,
      name: k.name,
      // On the profile: "you have it"; only a skill finished on another path is "learned".
      caption: levels.has(k.id) ? `Level ${levels.get(k.id)} · you have it` : "Already learned",
      state: "have",
      column: 0,
      row: homes.length + own.length + i,
      needs: [],
      unlocks: k.id === lang ? roots : [],
    }),
  );
  const homeNodes = homes.map((h, row): SkillTreeNode => ({
    id: h,
    name: HOME_NAMES[h] ?? h,
    caption: `Level ${levels.get(h) ?? 3} · carries over`,
    state: "have",
    column: 0,
    row,
    needs: [],
    unlocks: spec.skills.filter((s) => s.home === h).map((s) => s.id),
  }));
  const rowIn = (x: StepState) => states.filter((y) => y.step.tier === x.step.tier).indexOf(x);
  const tier2 = states.filter((x) => x.step.tier === 2).length;
  const doneIds = new Set(states.filter((x) => x.status === "done").map((x) => x.step.id));
  const stepNodes = states.map((x, i): SkillTreeNode => ({
    id: x.step.id,
    name: x.step.tier === 3 ? `${spec.target} API` : x.step.short,
    ...nodeOf(x, built, i + 1, doneIds),
    column: x.step.tier,
    row: x.step.tier === 3 ? Math.floor((tier2 - 1) / 2) : rowIn(x),
    needs: [
      ...x.step.needs,
      ...(x.step.skill?.home ? [x.step.skill.home] : []),
      ...(lang && roots.includes(x.step.id) ? [lang] : []),
    ],
    unlocks: unlocksOf(x.step.id),
  }));
  const carries = spec.skills.flatMap((s) =>
    s.home ? [{ from: s.home, to: s.id, kind: "carries_over" as const }] : [],
  );
  const fromLang = lang
    ? roots.map((to) => ({ from: lang, to, kind: "carries_over" as const }))
    : [];
  const prereqs = states.flatMap((x) =>
    x.step.needs.map((n) => ({ from: n, to: x.step.id, kind: "prerequisite" as const })),
  );
  const rows = Math.max(
    homes.length + own.length + known.length + tools.length,
    ...[1, 2].map((t) => states.filter((x) => x.step.tier === t).length),
  );
  const left = new Set([...homes, ...own, ...known.map((k) => k.id), ...tools]);
  const knownLinks = known.flatMap((k) =>
    (k.needs ?? []).map((n) => ({ from: n, to: k.id, kind: "prerequisite" as const })),
  );
  const steps = states.map((x) => ({ ...x.step, knownNeeds: x.step.skill?.knownNeeds }));
  const edges = [...carries, ...fromLang, ...prereqs];
  const feeds = feedsOf(steps, left, knownLinks, edges);
  // Linked before the left side is split, so a language line that crosses the tools column
  // (JavaScript → Node.js) gets its own lane there.
  const nodes = [...homeNodes, ...ownNodes, ...knownNodes, ...stepNodes];
  return withHomeColumns(withEdges({ columns: COLUMNS, rows, nodes, edges }, feeds));
}
