// Mock only. "Stacks learned" on the experience card: each stack goal whose path was finished
// (remembered when its last step was done), with the skills finished on it. Never typed in.
import type { ExperienceStack } from "@/types";

import { linkedOf } from "../core/experience";
import { earnedKeys } from "../core/paths";
import { scenario } from "../core/scenario";
import { parsePathKey } from "../core/stacks/edits";
import { stackSpec, stepsOf } from "../core/stacks/spec";
import { learningOf } from "./learn";

const THIS_YEAR = 2026;

/** "Finished 7 Dec 2026, 00:15"; just the year for a path finished before times were kept. */
function finishedText(at: string | undefined): string {
  if (!at) return String(THIS_YEAR);
  const when = new Date(at).toLocaleString("en-GB", {
    day: "numeric",
    month: "short",
    year: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
  return `Finished ${when}`;
}

/** The latest path state per stack (the active path first, then saved ones). */
function pathsByStack() {
  const byKey = new Map<string, NonNullable<ReturnType<typeof parsePathKey>>>();
  for (const k of earnedKeys()) {
    const p = parsePathKey(k);
    if (p && stackSpec(p.key) && !byKey.has(p.key)) byKey.set(p.key, p);
  }
  return byKey;
}

/** Stack goals finished once (a role or project built on a stack is listed as a project). */
export function finishedStacks(): string[] {
  const s = scenario();
  const fromPaths = [...pathsByStack().values()]
    .filter((p) => p.done >= stepsOf(p.spec).length)
    .filter((p) => !(s.goal === p.key && s.goalMeta))
    .map((p) => p.key);
  return [...new Set([...(s.finishedStacks ?? []), ...fromPaths])];
}

export function stacksLearned(owned: Map<string, number>): ExperienceStack[] {
  const s = scenario();
  const paths = pathsByStack();
  return finishedStacks().flatMap((id) => {
    const p = paths.get(id);
    if (!p) return [];
    const skills = stepsOf(p.spec)
      .slice(0, p.done)
      .flatMap((x) => (x.skill ? [{ skillId: x.id, name: x.short }] : []));
    return [
      {
        id,
        name: p.spec.title,
        period: finishedText(s.finishedAt?.[id]),
        skills: linkedOf(skills, owned),
        learning: learningOf("stack", id),
        // Only the active goal's path can grow, so only it offers "Learn a skill".
        canLearn: s.pathGenerated && s.goal === id && !s.goalMeta,
      },
    ];
  });
}

/** The stack's title for a learn target; null when it is not a stack the user finished. */
export const stackName = (id: string): string | null =>
  finishedStacks().includes(id) ? (stackSpec(id)?.title ?? null) : null;
