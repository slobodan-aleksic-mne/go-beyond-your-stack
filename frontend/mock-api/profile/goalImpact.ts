// Mock only. The goal preview's impact in the same shape as every other path change (stays done,
// what changes, what comes next), so the change-goal dialog shows it like the gap and Progress do.
// Nothing is written: it reads the current path and the path the new goal would start or resume.
import type { GoalChoice, PathChange } from "@/types";

import { goalOf } from "../core/goalOf";
import { savedPathOf } from "../core/paths";
import { scenario } from "../core/scenario";
import { parsePathKey, specOf } from "../core/stacks/edits";
import { activeStack } from "../core/stacks/session";
import { stepsOf, weeksText } from "../core/stacks/spec";

const hoursOf = (steps: { hours: number }[]) => steps.reduce((h, s) => h + s.hours, 0);

/** Null when the new goal's path is not a stack plan the mock can lay out (the rows still show). */
export function goalImpactOf(choice: GoalChoice): PathChange | null {
  const s = scenario();
  const { goal } = goalOf(choice);
  const saved = savedPathOf(goal);
  const back = saved ? parsePathKey(`${saved.variant}:${saved.done}`) : null;
  const spec = back?.spec ?? specOf(goal);
  if (!spec) return null;
  const steps = stepsOf(spec);
  const doneThere = back?.done ?? 0;
  const ahead = steps.slice(doneThere);
  const current = s.pathGenerated ? activeStack() : null;
  const now = current ? stepsOf(current.spec) : [];
  const finished = now.slice(0, current?.done ?? 0).map((x) => x.short);
  const hours = hoursOf(ahead);
  return {
    title: "Approve the new goal?",
    reason: back
      ? `Your ${spec.title} path comes back where you left it; your current path is saved.`
      : `A new ${spec.title} path starts; your current path is saved and comes back if you switch back.`,
    version: `${current?.spec.title ?? "No path"} → ${spec.title}`,
    kept: [...finished, ...steps.slice(0, doneThere).map((x) => x.short)],
    added: ahead.map((x) => x.short),
    // Not deleted: the current path's open steps are put aside with the saved path.
    removed: now.slice(current?.done ?? 0).map((x) => x.short),
    hoursDelta: `${hours} h on the new path`,
    next: ahead[0]?.name ?? null,
    ahead: `${ahead.length} ${ahead.length === 1 ? "step" : "steps"} · ${hours} h, ${weeksText(hours)}`,
  };
}
