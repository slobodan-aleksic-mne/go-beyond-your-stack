// Mock only. A profile skill's years as the API derives them: for a skill linked to roles or
// projects, the years those cover together (overlaps counted once); otherwise what the user typed.
import type { UserSkill } from "@/types";

import { projectYears } from "./experience";
import { scenario } from "./scenario";

const THIS_YEAR = 2026;

/** Years covered by these spans together: 2019–2021 and 2021–now make 7, not 2 + 5. */
function coveredYears(spans: [number, number][]): number {
  const sorted = [...spans].sort((a, b) => a[0] - b[0]);
  let total = 0;
  let cur: [number, number] | null = null;
  for (const [from, to] of sorted) {
    if (cur && from <= cur[1]) cur[1] = Math.max(cur[1], to);
    else {
      if (cur) total += Math.max(1, cur[1] - cur[0]);
      cur = [from, to];
    }
  }
  return cur ? total + Math.max(1, cur[1] - cur[0]) : 0;
}

/** Years from the roles and projects this skill is linked to; null when it is linked to none. */
export function experienceYears(skillId: string): number | null {
  const { roles, projects } = scenario().experience;
  const has = (x: { skills: { skillId: string }[] }) => x.skills.some((k) => k.skillId === skillId);
  const spans: [number, number][] = [
    ...roles.filter(has).map((r): [number, number] => [r.startYear, r.endYear ?? THIS_YEAR]),
    ...projects.filter(has).map((p): [number, number] => {
      const y = projectYears(p, roles);
      return [y.startYear, y.endYear ?? THIS_YEAR];
    }),
  ];
  return spans.length ? coveredYears(spans) : null;
}

export type EffectiveSkill = UserSkill & { yearsFromExperience: boolean };

/** The profile's skills with derived years where experience gives them. */
export const effectiveSkills = (skills = scenario().skills): EffectiveSkill[] =>
  skills.map((s) => {
    const derived = experienceYears(s.skillId);
    return derived === null
      ? { ...s, yearsFromExperience: false }
      : { ...s, years: derived, yearsFromExperience: true };
  });
