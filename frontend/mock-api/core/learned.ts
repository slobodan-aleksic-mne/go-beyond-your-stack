// Mock only. What finished learning paths gave the user, and the badges the API puts on it.
import type { LearnedBadge, UserSkill } from "@/types";

import data from "../skills/mocks/skills.json";
import { earnedKeys } from "./paths";
import { scenario } from "./scenario";
import { stackLearned } from "./stacks/profile";

const learnedByState = data.learned as Record<string, UserSkill[]>;

export const LEARNED_SKILL: LearnedBadge = {
  label: "Learned on path",
  hint: "You finished this skill's step on a learning path",
};
export const PATH_PROJECT: LearnedBadge = {
  label: "Learning path",
  hint: "Added when you completed this learning path",
};

/** Skills whose step is done on any path (the active one and saved ones), level unchecked. */
const finishedSkills = (): UserSkill[] =>
  earnedKeys().flatMap((k) => learnedByState[k] ?? stackLearned(k));

/** Finished skills at the level the user set; level 0 ones wait until a level is set. One row per
 * skill: plans name the same skill differently ("typescript" on the language goal, "ts-basics"
 * on TypeScript / Node.js), so a name seen once is not listed again (the higher level wins). */
export function learnedSkills(): UserSkill[] {
  const s = scenario();
  const byName = new Map<string, UserSkill>();
  for (const l of finishedSkills()) {
    const row = { ...l, level: s.learnedLevels[l.skillId] ?? l.level };
    const key = row.name.toLowerCase();
    if (row.level > (byName.get(key)?.level ?? 0)) byName.set(key, row);
  }
  return [...byName.values()];
}

/** The badge for a skill finished on a path (completion, not mastery); null otherwise. */
export function learnedBadge(skillId: string): LearnedBadge | null {
  return finishedSkills().some((l) => l.skillId === skillId) ? LEARNED_SKILL : null;
}
