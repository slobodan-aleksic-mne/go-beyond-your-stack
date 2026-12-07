// Mock only. GET /api/v1/users/{user_id}/gap-items for a stack goal: the skills the graph lists for the stack,
// minus what the user has, as a tree, cards per tier and a learn-first order.
import type { GapCard, StackGap } from "@/types";

import { stackTree } from "./tree";
import { HOME_NAMES, statesOf, tierLabel, weeksText, type StackSpec, type StepState } from "./spec";

const builtNote = (version: number) =>
  `Your path (version ${version}) is built from this gap. Adding or removing a skill saves a new path version; finished steps stay done and can't be removed.`;
const COMPLETE = "Your path is complete, so this gap no longer changes.";

type Input = {
  spec: StackSpec;
  built: boolean;
  done: number;
  started: boolean;
  title: string;
  levels: Map<string, number>;
  /** Graph skills the user can add: the stack's extras and any skill they removed. */
  addable: { skillId: string; name: string }[];
  version: number;
};

function card(x: StepState, all: StepState[], built: boolean, rank: number | null): GapCard | null {
  const s = x.step.skill;
  if (!s) return null;
  const names = (ids: string[]) => ids.map((id) => all.find((y) => y.step.id === id)?.step.short);
  const unlocks = all.filter((y) => y.step.needs.includes(s.id)).map((y) => y.step.short);
  const open = s.needs.filter((n) => all.find((y) => y.step.id === n)?.status !== "done");
  const state = !built
    ? s.source === "user"
      ? { label: "Added by you · after the language basics", tone: "ready" as const }
      : s.base > 0
        ? { label: `Partly known from ${s.carry?.from ?? "your stack"}`, tone: "partly" as const }
        : s.needs.length
          ? { label: `Locked · needs ${names(s.needs).join(", ")}`, tone: "locked" as const }
          : { label: "Ready to start", tone: "ready" as const }
    : x.status === "done"
      ? { label: "Done", tone: "done" as const }
      : x.status === "locked"
        ? {
            label: open.length
              ? `Locked · needs ${names(open).join(", ")}`
              : `Locked · ${x.lockNote ? x.lockNote.charAt(0).toLowerCase() + x.lockNote.slice(1) : "after the steps before it"}`,
            tone: "locked" as const,
          }
        : x.status === "in_progress"
          ? { label: "In progress", tone: "progress" as const }
          : { label: "Up next", tone: "ready" as const };
  return {
    skillId: s.id,
    name: s.name,
    xp: x.step.xp,
    source: s.source ?? "graph",
    status: "in_gap",
    stateLabel: state.label,
    stateTone: state.tone,
    unlocks: unlocks.length ? `Unlocks ${unlocks.join(", ")}` : null,
    carry: s.carry,
    newConcept: s.newConcept,
    level: { from: s.base, to: s.target, text: `Lv ${s.base} → ${s.target} · ${s.hours} h` },
    removable: x.status !== "done",
    reviewable: false,
    priority:
      rank === null
        ? null
        : { rank, label: rank === 1 ? "Start here" : rank <= 3 ? "Next" : "Later", reason: s.why },
  };
}

export function stackGap(input: Input): StackGap {
  const { spec, built, done, started, title, levels, addable, version } = input;
  const states = statesOf(spec, built ? done : 0, started);
  const skills = states.filter((x) => x.step.skill);
  const open = skills.filter((x) => x.status !== "done");
  const rankOf = (id: string) => {
    const i = open.findIndex((x) => x.step.id === id);
    return i < 0 ? null : i + 1;
  };
  const hours = skills.reduce((h, x) => h + x.step.hours, 0);
  const left = open.reduce((h, x) => h + x.step.hours, 0);
  const xpTotal = skills.reduce((t, x) => t + x.step.xp, 0);
  const xpEarned = xpTotal - open.reduce((t, x) => t + x.step.xp, 0);
  const homes = [...new Set(spec.skills.flatMap((s) => (s.home ? [HOME_NAMES[s.home]] : [])))];
  const first = open[0]?.step;
  const complete = built && done >= states.length;
  const group = (tier: 1 | 2, title: string) => {
    const cards = skills.filter((x) => x.step.tier === tier);
    const xp = cards.reduce((t, x) => t + x.step.xp, 0);
    return {
      id: `tier${tier}`,
      title,
      meta: `${cards.length} skills · ${xp} XP`,
      cards: cards.flatMap((x) => card(x, states, built, rankOf(x.step.id)) ?? []),
    };
  };
  return {
    mode: "stack",
    editable: !complete,
    quest: {
      title,
      tierLabel: tierLabel(spec.tier),
      tier: spec.tier,
      hours,
      xpTotal,
      xpEarned,
      xpPercent: xpTotal ? Math.round((xpEarned / xpTotal) * 100) : 0,
      headStart: spec.headStart,
      estimate: built
        ? `${weeksText(left).replace("about", "About")} · ${left} of ${hours} h left`
        : `${weeksText(hours).replace("about", "About")} · ${hours} h`,
    },
    action: built ? "continue" : "generate",
    notice: null,
    lockNote: complete ? COMPLETE : built ? builtNote(version) : null,
    tree: stackTree(spec, states, built, levels),
    order: open.length
      ? {
          text: open.map((x) => x.step.short).join(" → "),
          source: "graph",
          note: homes.length
            ? `Ordered by the skill graph: prerequisites first, then what your ${homes.join(", ")} make easier.`
            : "Ordered by the skill graph: prerequisites first.",
        }
      : null,
    groups: [group(1, "Tier 1 · Foundations"), group(2, "Tier 2 · Core")],
    startHere: first?.skill
      ? { skillId: first.id, name: first.short, text: first.skill.why }
      : null,
    addable: complete ? [] : addable,
  };
}
