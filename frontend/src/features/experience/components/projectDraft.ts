import type { LinkedSkill, RoleProject, RoleProjectInput, SkillLink } from "@/types";

import type { YearsDraft } from "./YearRange";

/** A project being typed in a dialog; an id means an edit. Its years stay text until saved. */
export type ProjectDraft = Omit<RoleProjectInput, "startYear" | "endYear"> & YearsDraft;
export const emptyProject: ProjectDraft = {
  name: "",
  summary: "",
  skills: [],
  from: "",
  to: "",
  current: false,
};

/** Linked skills as an edit form starts them: at the profile's level, or 3 when not on it. */
export const linksOf = (skills: LinkedSkill[]): SkillLink[] =>
  skills.map((s) => ({
    skillId: s.skillId,
    name: s.name,
    level: s.level ?? 3,
    depth: s.depth,
    learned: s.learned,
  }));

/** Saved years as the form shows them. */
export const yearsOf = (y: { startYear: number; endYear: number | null }): YearsDraft => ({
  from: String(y.startYear),
  to: y.endYear === null ? "" : String(y.endYear),
  current: y.endYear === null,
});

/** Typed years as the API takes them; a blank or bad year is the API's to reject. */
export const yearsFrom = (d: YearsDraft) => ({
  startYear: Number(d.from),
  endYear: d.current ? null : Number(d.to),
});

/** A saved project as its edit form starts it. */
export const draftOf = (p: Omit<RoleProject, "id"> & { id?: string }): ProjectDraft => ({
  id: p.id,
  name: p.name,
  summary: p.summary,
  skills: linksOf(p.skills),
  ...yearsOf(p),
});

/** A draft as the API takes it. */
export const inputOf = ({ from, to, current, ...p }: ProjectDraft): RoleProjectInput => ({
  ...p,
  ...yearsFrom({ from, to, current }),
});
