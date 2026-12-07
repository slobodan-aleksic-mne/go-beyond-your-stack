import type { LearnedBadge } from "./learned";

/** A skill on the profile (source "profile") or a level set after finishing a step ("path"). */
export type UserSkill = {
  skillId: string;
  name: string;
  category: string;
  years: number | null;
  level: number;
  source: "profile" | "path";
};

/** A role ("Backend developer · Shopwave") or project the skill was used in. */
export type SkillUse = { id: string; kind: "role" | "project"; label: string };

export type SkillFilter = "all" | "experience" | "path";
/** Order inside each group: last used, most years, or best known. */
export type SkillSort = "recent" | "years" | "level";

/** One row of the profile: years and what it carries over to, or "from finished steps". */
export type SkillRowView = {
  skillId: string;
  name: string;
  source: "profile" | "path";
  detail: string;
  /** The roles and projects this skill is linked to, shown as tags. */
  usedIn: SkillUse[];
  /** The green badge when a learning path taught it (also for a skill on the profile); else null. */
  learned: LearnedBadge | null;
  years: number | null;
  /** False when roles or projects give the years (they show in `detail`) or for path skills. */
  yearsEditable: boolean;
  level: number;
  levelWord: string;
  removable: boolean;
  /** Set when other skills build on this one: removing it removes them too, so ask first. */
  removeWarning: string | null;
};

/** GET /api/v1/users/{user_id}/skills?filter=: skills grouped by category, filters and quick-add chips. */
export type UserSkills = {
  filters: { id: SkillFilter; label: string }[];
  sorts: { id: SkillSort; label: string }[];
  groups: { id: string; title: string; meta: string; skills: SkillRowView[] }[];
  /** Words for levels 1–5: Basics, Working, Solid, Strong, Expert. */
  levelWords: string[];
  quickAdd: { label: string; skills: SkillOption[] };
};

/** A graph skill from search, or a custom one the user names. */
export type SkillOption = {
  /** Null for a custom skill: it has no id until it is saved. */
  skillId: string | null;
  name: string;
  category: string;
  custom?: boolean;
  /** The green badge when a learning path taught it (skill link search). */
  learned?: LearnedBadge | null;
  /** Ancestors not on the profile yet, outermost first (Python for Django): added with it. */
  parents?: { skillId: string; name: string; category: string }[];
  /** The skill with all its ancestors, owned or not ("TypeScript / Angular"), from the API. */
  chain?: string;
  /** Why it can't be picked here ("You have it", "In your path"): listed greyed out. */
  unavailable?: string | null;
};

export type SkillEdit = { skillId: string; years: number | null; level: number };

/** POST /api/v1/users/{user_id}/skills: the picked skill with the user's level and years. */
type Rated = { level: number; years: number };
/** POST …/skills: the skill and its missing parents, each with its own years and level. */
export type SkillCreate = Omit<SkillOption, "parents"> &
  Rated & { parents?: (NonNullable<SkillOption["parents"]>[number] & Rated)[] };
