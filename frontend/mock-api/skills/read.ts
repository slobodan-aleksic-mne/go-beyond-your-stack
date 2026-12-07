// Mock read of the profile's skills: rows grouped by category, as the API will return them.
import { homeQuickAdd } from "../core/homeSuggest";
import { descendantsIn } from "../core/parents";
import { learnedBadge, learnedSkills } from "../core/learned";
import { mockRead } from "../core/mode";
import { scenario } from "../core/scenario";
import { effectiveSkills } from "../core/skillYears";
import { stackSkillInfo } from "../core/stacks/content";
import type {
  SkillFilter,
  SkillRowView,
  SkillSort,
  SkillUse,
  UserSkill,
  UserSkills,
} from "@/types";

import data from "./mocks/skills.json";
import { SORTS, sortSkills } from "./sort";

const carries = data.carries as Partial<Record<string, Record<string, string>>>;
const groupOf = new Map(data.groups.flatMap((g) => g.categories.map((c) => [c, g.id])));

const short = (t: string) => (t.length > 40 ? `${t.slice(0, 39)}…` : t);

/** The roles, then the projects, this skill is linked to: one tag each. */
function usedIn(skillId: string): SkillUse[] {
  const e = scenario().experience;
  const has = (x: { skills: { skillId: string }[] }) => x.skills.some((k) => k.skillId === skillId);
  return [
    ...e.roles.filter(has).map((r) => ({
      id: r.id,
      kind: "role" as const,
      label: short(r.company ? `${r.title} · ${r.company}` : r.title),
    })),
    ...e.projects
      .filter(has)
      .map((p) => ({ id: p.id, kind: "project" as const, label: short(p.name) })),
  ];
}

/** Removing a parent removes what builds on it: the API names them, so the UI can ask first. */
function removeWarning(skillId: string): string | null {
  const owned = scenario().skills;
  const kids = descendantsIn(
    skillId,
    owned.map((x) => x.skillId),
  );
  const names = owned.filter((x) => kids.includes(x.skillId)).map((x) => x.name);
  if (!names.length) return null;
  const list = names.length > 1 ? `${names.slice(0, -1).join(", ")} and ${names.at(-1)}` : names[0];
  return `${list} ${names.length > 1 ? "build" : "builds"} on it and will be removed too.`;
}

function rowOf(s: UserSkill & { yearsFromExperience?: boolean }): SkillRowView {
  const carry = carries[scenario().goal]?.[s.skillId];
  const years = s.years === null ? "" : `${s.years} ${s.years === 1 ? "year" : "years"}`;
  return {
    skillId: s.skillId,
    name: s.name,
    source: s.source,
    // "Finished on a path" is the learned badge's hover text, not a detail line.
    detail: [s.yearsFromExperience ? years : "", carry && `carries over to ${carry}`]
      .filter(Boolean)
      .join(" · "),
    learned: learnedBadge(s.skillId),
    usedIn: usedIn(s.skillId),
    years: s.years,
    // Linked skills take their years from roles and projects; the rest are typed by the user.
    yearsEditable: s.source === "profile" && !s.yearsFromExperience,
    level: s.level,
    levelWord: data.levelWords[s.level - 1] ?? "",
    removable: s.source === "profile",
    removeWarning: removeWarning(s.skillId),
  };
}

/** A path skill saved as "Custom" by an older link keeps its graph category (Elixir → Languages). */
const withGraphCategory = <T extends UserSkill>(x: T): T =>
  x.category === "Custom"
    ? { ...x, category: stackSkillInfo(x.skillId)?.category ?? x.category }
    : x;

/** GET /api/v1/users/{user_id}/skills?filter=&sort=: rows grouped by category, sorted inside each group. */
export function fetchUserSkills(filter: SkillFilter, sort: SkillSort): Promise<UserSkills> {
  return mockRead(() => {
    const s = scenario();
    // A skill also on the profile shows once, as the profile's row (with the learned badge).
    const owns = (l: UserSkill) =>
      s.skills.some(
        (x) => x.skillId === l.skillId || x.name.toLowerCase() === l.name.toLowerCase(),
      );
    const learned = learnedSkills().filter((l) => !owns(l));
    // "Learned on path" also lists a learned skill that is on the profile too (one row each).
    const taught = new Set(learnedSkills().map((l) => l.skillId));
    const profile = effectiveSkills(s.skills).map(withGraphCategory);
    const all = sortSkills(
      [
        ...(filter === "path" ? profile.filter((x) => taught.has(x.skillId)) : profile),
        ...(filter === "experience" ? [] : learned),
      ],
      sort,
    );
    const groups = data.groups
      .map((g) => {
        const skills = all.filter((x) => (groupOf.get(x.category) ?? "custom") === g.id).map(rowOf);
        const n = skills.length;
        return { id: g.id, title: g.title, meta: `${n} ${n === 1 ? "skill" : "skills"}`, skills };
      })
      .filter((g) => g.skills.length > 0);
    const owned = new Set(s.skills.map((x) => x.skillId));
    const homeStack = s.user?.homeStack ?? "";
    const home = homeStack.split(" / ").pop();
    return {
      filters: data.filters as UserSkills["filters"],
      sorts: SORTS,
      groups,
      levelWords: data.levelWords,
      // From the home stack's part of the skill graph (no home stack: tools everyone uses).
      quickAdd: {
        label: home ? `Common for ${home} developers` : "Common for developers",
        skills: homeQuickAdd(homeStack, owned),
      },
    };
  });
}
