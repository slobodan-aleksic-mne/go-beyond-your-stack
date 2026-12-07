import type { LearnedBadge } from "./learned";

/** A graph (or custom) skill linked to a role or project; `onProfile` styles the chip. */
export type LinkedSkill = {
  skillId: string;
  name: string;
  onProfile: boolean;
  /** Display only: how far it nests under its linked parents (Django under Python is 1). */
  depth: number;
  /** The profile's level, so an edit form starts from it; null when not on the profile. */
  level: number | null;
  /** The green badge's text when a learning path taught it; null otherwise. */
  learned: LearnedBadge | null;
};

/** A skill on the user's path for this role or project, linked here once its step is done. */
export type LearningSkill = { skillId: string; name: string; hint: string };

/** A past or current role, e.g. "Backend Engineer · Shopwave · 2021–Present". */
export type ExperienceRole = {
  id: string;
  title: string;
  company: string;
  /** e.g. "2021–Present"; the API formats it. */
  period: string;
  current: boolean;
  /** The raw years, for the edit form. */
  startYear: number;
  endYear: number | null;
  skills: LinkedSkill[];
  /** Skills being learned for it on the path. */
  learning: LearningSkill[];
  /** The projects built in this role, for the role's edit form. */
  projects: RoleProject[];
};

/** A project as its role's edit form shows it. */
export type RoleProject = {
  id: string;
  name: string;
  summary: string;
  startYear: number;
  endYear: number | null;
  skills: LinkedSkill[];
};

export type ExperienceProject = {
  id: string;
  name: string;
  summary: string;
  /** The role it was built in, or null for a side project. */
  roleId: string | null;
  /** e.g. "At Shopwave"; null for a side project. */
  context: string | null;
  /** e.g. "2022–2024"; the API formats it. */
  period: string;
  current: boolean;
  /** The raw years, for the edit form; endYear null while it is ongoing. */
  startYear: number;
  endYear: number | null;
  skills: LinkedSkill[];
  /** Skills being learned for it on the path. */
  learning: LearningSkill[];
  /** Set when finishing a learning path added it: a short badge and its tooltip. */
  origin: LearnedBadge | null;
};

/** GET /api/v1/users/{user_id}/roles and …/projects: roles newest first, projects, and where they came from. */
/** A stack whose learning path is finished: derived from the path, never typed in. */
export type ExperienceStack = {
  /** The stack's key, e.g. "node". */
  id: string;
  name: string;
  period: string;
  skills: LinkedSkill[];
  learning: LearningSkill[];
  /** True for the active goal's stack: only its path can grow with "Learn a skill". */
  canLearn: boolean;
};

export type Experience = {
  roles: ExperienceRole[];
  projects: ExperienceProject[];
  /** "Stacks learned": finished stack goals, newest first. */
  stacks: ExperienceStack[];
  /** e.g. "Imported from ana-kovac-cv.pdf · 2 roles, 2 projects"; null when added by hand. */
  importNote: string | null;
};

/**
 * A skill to link: a graph id, or a custom one (id "custom-…") created from its name. Saving adds
 * it to the profile at this level (years from the role's or project's dates); a level never goes down.
 */
export type SkillLink = {
  skillId: string;
  name: string;
  level: number;
  /** Display only, from the API: how far it nests under its linked parents. */
  depth?: number;
  /** Display only, from the API's reads: the green badge for a skill learned on a path. */
  learned?: LearnedBadge | null;
};

/** What a role or project write changed on the profile, for the confirmation. */
export type ExperienceSaved = { message: string };

/** A role with the skills it used and the projects built in it, saved in one transaction. */
export type RoleCreate = {
  title: string;
  company: string;
  startYear: number;
  /** null while the role is current. */
  endYear: number | null;
  skills: SkillLink[];
  projects: Omit<ProjectCreate, "roleId">[];
};

/** A project sent with its role: with an id it is edited, without one it is created. */
export type RoleProjectInput = Omit<ProjectCreate, "roleId"> & { id?: string };

/**
 * PUT …/roles/{role_id}: the role, its skill links and its projects in one transaction.
 * The role's projects left out of the list are removed.
 */
export type RoleUpdate = Omit<RoleCreate, "projects"> & {
  id: string;
  projects: RoleProjectInput[];
};

/** PUT …/projects/{project_id} */
export type ProjectUpdate = ProjectCreate & { id: string };

/** A project, in a role or on its own (roleId null). */
export type ProjectCreate = {
  name: string;
  summary: string;
  /** Inside the role's years when it has a role; null while ongoing. */
  startYear: number;
  endYear: number | null;
  roleId: string | null;
  skills: SkillLink[];
};
