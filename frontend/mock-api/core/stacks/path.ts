// Mock only. GET /api/users/{id}/path for a stack goal: version 1, built from the skill graph.
import type { PathStep, PathView, WeekPlan } from "@/types";

import { perWeek, statesOf, weeksText, type StackSpec, type StepState } from "./spec";

const TIERS = [
  { id: "tier1", tier: 1, title: "Tier 1 · Foundations" },
  { id: "tier2", tier: 2, title: "Tier 2 · Core" },
  { id: "capstone", tier: 3, title: "Capstone" },
] as const;

function stepView({ step, status, lockNote }: StepState): PathStep {
  const lv = step.skill ? ` · Lv ${step.skill.base} → ${step.skill.target}` : "";
  const cost = step.xp ? ` · ${step.hours} h · +${step.xp} XP` : "";
  const line = {
    done: step.xp ? `Done · ${step.hours} h · ${step.xp} XP` : "Done",
    in_progress: `In progress${cost}${lv}`,
    up_next: `Up next${cost}${lv}`,
    locked: step.xp ? `Locked · ${step.hours} h · +${step.xp} XP` : "Locked",
  }[status];
  const why = step.skill?.why ?? "Puts every skill together in one project.";
  const current = status === "in_progress" || status === "up_next";
  return {
    skillId: step.id,
    name: step.name,
    status,
    statusLine: line,
    lockNote,
    source: step.skill?.source ?? "graph",
    xp: step.xp,
    canMarkDone: current,
    reason: status === "done" ? null : current ? `Current step: finish it first. ${why}` : why,
  };
}

/** This week and next at the user's hours per week, in path order. */
function weekPlanOf(open: StepState[]): WeekPlan | null {
  const work = open.filter((s) => s.step.hours > 0);
  if (work.length === 0) return null;
  const weeks: WeekPlan["weeks"] = [];
  let i = 0;
  let spent = 0; // hours of work[i] already planned
  for (const label of ["This week", "Next week"]) {
    let left = perWeek();
    const items: WeekPlan["weeks"][number]["items"] = [];
    for (let next = work[i]; left > 0 && next; next = work[i]) {
      const step = next.step;
      const take = Math.min(left, step.hours - spent);
      const whole = spent === 0 && take === step.hours;
      const text = whole
        ? `Start and finish · ${take} h`
        : spent === 0
          ? `Start · ${take} of ${step.hours} h`
          : `Finish · ${take} h`;
      items.push({ skillId: step.id, name: step.short, text });
      left -= take;
      spent += take;
      if (spent === step.hours) [i, spent] = [i + 1, 0];
    }
    if (items.length) weeks.push({ label, hours: Math.round((perWeek() - left) * 10) / 10, items });
  }
  const rest = work.slice(i).reduce((h, s) => h + s.step.hours, 0) - spent;
  const later = rest > 0 ? `Then: ${rest} h more · ${weeksText(rest)}` : "Then: the capstone";
  return { hoursPerWeek: perWeek(), weeks, later };
}

export function stackPath(
  spec: StackSpec,
  done: number,
  started: boolean,
  title: string,
  version: number,
): PathView {
  const states = statesOf(spec, done, started);
  const total = states.reduce((h, s) => h + s.step.hours, 0);
  const xpTotal = states.reduce((x, s) => x + s.step.xp, 0);
  const finished = states.filter((s) => s.status === "done");
  const xpEarned = finished.reduce((x, s) => x + s.step.xp, 0);
  const left = total - finished.reduce((h, s) => h + s.step.hours, 0);
  const current = states[done];
  const pct = (a: number, b: number) => (b ? Math.round((a / b) * 100) : 0);
  return {
    versionNumber: version,
    goalTitle: title,
    updated: "updated today",
    orderSource: "graph",
    notesSource: "ai",
    changeNote: null,
    summary: {
      doneSteps: done,
      totalSteps: states.length,
      stepsPercent: pct(done, states.length),
      xpEarned,
      xpTotal,
      xpPercent: pct(xpEarned, xpTotal),
      hoursLeft: left,
      weeksLeft: left ? weeksText(left) : "the capstone is left",
      hoursPerWeek: perWeek(),
    },
    continueStep: current
      ? { skillId: current.step.id, label: `Continue: ${current.step.short}` }
      : null,
    weekPlan: weekPlanOf(states.slice(done)),
    tiers: TIERS.map((t) => {
      const steps = states.filter((s) => s.step.tier === t.tier);
      const hours = steps.reduce((h, s) => h + s.step.hours, 0);
      const meta =
        t.tier === 3
          ? "1 step"
          : `${steps.length} ${steps.length === 1 ? "step" : "steps"} · ${hours} h`;
      return { id: t.id, title: t.title, meta, steps: steps.map(stepView) };
    }).filter((t) => t.steps.length > 0),
    timeline: [], // filled in by the session, which has the skill tree
  };
}
