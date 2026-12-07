// Mock only. GET /api/v1/users/{user_id}/skills?sort=: the order of skills inside each group.
// "recent": the last year a role or project used it (a path skill: this year), then the newest
// added; "years": most years first; "level": best known first, then most years.
import type { SkillSort, UserSkill } from "@/types";

import { scenario } from "../core/scenario";

const THIS_YEAR = 2026;

export const SORTS: { id: SkillSort; label: string }[] = [
  { id: "recent", label: "Most recent" },
  { id: "years", label: "Most years" },
  { id: "level", label: "Best known" },
];

export const sortOf = (raw: string | undefined): SkillSort =>
  SORTS.find((s) => s.id === raw)?.id ?? "recent";

/** The last year the skill was used in a role or project; a path skill counts as this year. */
function lastUsed(s: UserSkill): number {
  const { roles, projects } = scenario().experience;
  const uses = [...roles, ...projects].filter((x) => x.skills.some((k) => k.skillId === s.skillId));
  // A role or project still running (no end year) counts as this year.
  const years = uses.map((x) => x.endYear ?? THIS_YEAR);
  if (s.source !== "profile" || scenario().learnedLevels[s.skillId]) years.push(THIS_YEAR);
  return years.length ? Math.max(...years) : 0;
}

export function sortSkills<T extends UserSkill>(rows: T[], sort: SkillSort): T[] {
  const order = new Map(rows.map((r, i) => [r.skillId, i]));
  const added = (r: T) => order.get(r.skillId) ?? 0;
  const by: Record<SkillSort, (a: T, b: T) => number> = {
    recent: (a, b) => lastUsed(b) - lastUsed(a) || added(b) - added(a),
    years: (a, b) => (b.years ?? -1) - (a.years ?? -1) || b.level - a.level,
    level: (a, b) => b.level - a.level || (b.years ?? -1) - (a.years ?? -1),
  };
  return [...rows].sort(by[sort]);
}
