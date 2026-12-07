// Mock only, deleted with the mocks. What the experience reads share: periods, project years and
// linked skills with the profile's level.
import { depthIn } from "./parents";
import type { LinkedSkill } from "@/types";
import { learnedBadge } from "./learned";

import type { StoredProject, StoredRole } from "./scenario";

export const period = (from: number, to: number | null) =>
  to === null ? `${from}–Present` : to === from ? `${from}` : `${from}–${to}`;

/** A project's years; older saved projects without dates take their role's, or this year. */
export function projectYears(p: StoredProject, roles: StoredRole[]) {
  const role = roles.find((r) => r.id === p.roleId);
  const startYear = p.startYear ?? role?.startYear ?? 2026;
  const endYear = p.startYear === undefined ? (role?.endYear ?? null) : (p.endYear ?? null);
  return { startYear, endYear, period: period(startYear, endYear), current: endYear === null };
}

/** "At Shopwave" for a project built in a role; null for a side project. */
export function projectContext(p: StoredProject, roles: StoredRole[]): string | null {
  const role = roles.find((r) => r.id === p.roleId);
  if (!role) return null;
  return role.company ? `At ${role.company}` : `As ${role.title}`;
}

/** Links marked with the profile's level for each skill (null when not on the profile). */
export const linkedOf = (
  skills: { skillId: string; name: string }[],
  levels: Map<string, number>,
) =>
  skills.map((s): LinkedSkill => ({
    skillId: s.skillId,
    depth: depthIn(s.skillId, new Set(skills.map((x) => x.skillId))),
    name: s.name,
    onProfile: levels.has(s.skillId),
    level: levels.get(s.skillId) ?? null,
    learned: learnedBadge(s.skillId),
  }));
