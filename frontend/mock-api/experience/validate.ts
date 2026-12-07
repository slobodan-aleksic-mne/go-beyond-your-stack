// The API's checks for roles and projects (422 with a message per field) and their stored rows.
import { ApiError } from "@/api/client";
import type { ProjectCreate, RoleCreate, SkillLink } from "@/types";

import { linksWithParents } from "../core/parents";
import { jobTitleOf } from "./jobTitles";
import data from "./mocks/experience.json";

export const THIS_YEAR = 2026;
const byId = new Map(data.catalog.map((c) => [c.skillId, c]));

export function fail(fields: Record<string, string>): void {
  if (Object.keys(fields).length) throw new ApiError(422, "Check the highlighted fields.", fields);
}

export function text(fields: Record<string, string>, key: string, value: string, max: number) {
  const v = value.trim();
  if (!v) fields[key] = "Fill this in.";
  else if (v.length > max) fields[key] = `Keep it under ${max} characters.`;
}

/** The stored links: a child's missing ancestors are linked too, right before it. */
export const links = (skills: SkillLink[]) =>
  linksWithParents(skills).map((s) => ({
    skillId: s.skillId,
    name: byId.get(s.skillId)?.name ?? s.name.trim().slice(0, 80),
  }));

type Years = { startYear: number; endYear: number | null };

/** From and to: real years, in order, and inside the role's years when there is a role. */
function checkYears(fields: Record<string, string>, y: Years, at: string, within?: Years) {
  const { startYear: from, endYear: to } = y;
  const lo = within?.startYear ?? 1970;
  const hi = within?.endYear ?? THIS_YEAR;
  const inRole = within ? " (the role's years)" : "";
  if (!Number.isInteger(from) || from < lo || from > hi)
    fields[`${at}startYear`] = `Enter a year from ${lo} to ${hi}${inRole}.`;
  else if (to === null && within && within.endYear !== null)
    fields[`${at}endYear`] = `The role ended in ${hi}; enter a year up to ${hi}.`;
  else if (to !== null && (!Number.isInteger(to) || to < from || to > hi))
    fields[`${at}endYear`] = `Enter a year from ${from} to ${hi}${inRole}.`;
}

/** One project's checks; keys are prefixed for a project inside a role ("projects.0.name"). */
export function checkProject(
  fields: Record<string, string>,
  p: Omit<ProjectCreate, "roleId">,
  at = "",
  role?: Years,
) {
  text(fields, `${at}name`, p.name, 80);
  checkYears(fields, p, at, role);
  if (p.summary.trim().length > 300) fields[`${at}summary`] = "Keep it under 300 characters.";
  if (p.skills.length > 12) fields[`${at}skills`] = "Link at most 12 skills.";
  if (p.skills.some(badLevel)) fields[`${at}skills`] = "Pick a level from 1 to 5 for each skill.";
}

export const badLevel = (s: SkillLink) => !Number.isInteger(s.level) || s.level < 1 || s.level > 5;

export const projectRow = (p: Omit<ProjectCreate, "roleId">, roleId: string | null) => ({
  id: `project-${crypto.randomUUID()}`,
  name: p.name.trim(),
  summary: p.summary.trim(),
  startYear: p.startYear,
  endYear: p.endYear,
  roleId,
  skills: links(p.skills),
});

/** Title (from the job title list), optional company, years and skill links: the checks a role create and update share. */
export function checkRole(fields: Record<string, string>, role: Omit<RoleCreate, "projects">) {
  if (!jobTitleOf(role.title)) fields.title = "Pick a job title from the list.";
  // The company is optional.
  if (role.company.trim().length > 80) fields.company = "Keep it under 80 characters.";
  checkYears(fields, role, "");
  if (role.skills.length > 20) fields.skills = "Link at most 20 skills.";
  if (role.skills.some(badLevel)) fields.skills = "Pick a level from 1 to 5 for each skill.";
}
