// Mock only. What a stack path adds to the profile: the goal card's progress, the skills
// finished on it (levels stay the user's to set), the badges earned and what carries over.
import type { CarryOver, GoalCard, UserSkill } from "@/types";

import { stackBadges } from "./badges";
import { parsePathKey } from "./edits";
import { stepsOf, weeksText, type StackSpec } from "./spec";

type ProgressPart = Pick<
  GoalCard,
  "progressLabel" | "progressCount" | "progressPercent" | "nextText" | "primary" | "changeLabel"
>;

/** The goal card's path line for a stack path after `done` steps. */
export function stackGoalProgress(spec: StackSpec, done: number, version: number): ProgressPart {
  const steps = stepsOf(spec);
  const next = steps[done];
  const left = steps.slice(done).reduce((h, s) => h + s.hours, 0);
  return {
    progressLabel: `Path version ${version}`,
    progressCount: `${done} of ${steps.length} steps`,
    progressPercent: Math.round((done / steps.length) * 100),
    nextText: next
      ? `Next: ${next.name}${left ? ` · ${weeksText(left)} left` : ""}`
      : "Every step is done. It's saved under Experience; Gap, Path and Progress wait for your next goal.",
    // A finished goal has no path to continue: choosing the next goal is the one action.
    primary: next ? { label: "Continue my path", to: "/path" } : null,
    changeLabel: next ? "Change goal" : "Choose your next goal",
  };
}

/** Skills finished on a stack path, at the level they started from until the user sets one. */
export function stackLearned(pathKey: string): UserSkill[] {
  const p = parsePathKey(pathKey);
  if (!p) return [];
  return stepsOf(p.spec)
    .slice(0, p.done)
    .flatMap((s) =>
      s.skill
        ? [
            {
              skillId: s.id,
              name: s.short,
              category: s.skill.category,
              years: null,
              level: s.skill.base,
              source: "path" as const,
            },
          ]
        : [],
    );
}

/** Badge titles earned on a stack path. */
export function stackEarned(pathKey: string): string[] {
  const p = parsePathKey(pathKey);
  if (!p) return [];
  return stackBadges(p.spec, stepsOf(p.spec), p.done)
    .filter((b) => b.earned)
    .map((b) => b.title);
}

/** "What carries over" on the goal card: the head start and three from → to pairs. */
export function stackCarryOver(spec: StackSpec): CarryOver {
  const pairs = spec.skills.flatMap((s) =>
    s.carry ? [{ from: s.carry.from, to: s.carry.to }] : [],
  );
  if (!pairs.length)
    return {
      headStart: null,
      items: [],
      text: "Nothing carries over yet: add the skills you have on this page to see your head start.",
    };
  return { headStart: `${spec.headStart}% head start`, items: pairs.slice(0, 3), text: null };
}
