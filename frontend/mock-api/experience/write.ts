// Mock writes that create and remove roles and projects; edits are in update.ts.
import { mockWrite } from "../core/mode";
import { scenario, updateScenario } from "../core/scenario";
import type { ExperienceSaved, ProjectCreate, RoleCreate } from "@/types";

import { datedLinks, mergeSkills, savedMessage } from "./profileSkills";
import { jobTitleOf } from "./jobTitles";
import { checkProject, checkRole, fail, links, projectRow } from "./validate";

/** POST /api/users/{id}/experience/roles: the role, its skills and its projects in one transaction. */
export function addRole(role: RoleCreate): Promise<ExperienceSaved> {
  return mockWrite(() => {
    const fields: Record<string, string> = {};
    checkRole(fields, role);
    const { startYear: from, endYear: to } = role;
    if (role.projects.length > 10) fields.projects = "Add at most 10 projects per role.";
    if (!fields.startYear && !fields.endYear)
      role.projects.forEach((p, i) => checkProject(fields, p, `projects.${i}.`, role));
    fail(fields);
    const e = scenario().experience;
    const id = `role-${crypto.randomUUID()}`;
    const row = {
      id,
      title: jobTitleOf(role.title) ?? role.title.trim(),
      company: role.company.trim(),
      startYear: from,
      endYear: to,
      skills: links(role.skills),
    };
    const merged = mergeSkills(datedLinks(role, ...role.projects));
    updateScenario({
      skills: merged.skills,
      experience: {
        ...e,
        roles: [...e.roles, row],
        projects: [...e.projects, ...role.projects.map((p) => projectRow(p, id))],
      },
    });
    return { message: savedMessage(row.title, merged.added, merged.updated) };
  });
}

/** POST /api/users/{id}/experience/projects: in a role, or a side project. */
export function addProject(project: ProjectCreate): Promise<ExperienceSaved> {
  return mockWrite(() => {
    const fields: Record<string, string> = {};
    const e = scenario().experience;
    const role = e.roles.find((r) => r.id === project.roleId);
    checkProject(fields, project, "", role);
    if (project.roleId && !role) fields.roleId = "This role no longer exists. Pick another one.";
    fail(fields);
    const row = projectRow(project, project.roleId);
    const merged = mergeSkills(datedLinks(project));
    updateScenario({ skills: merged.skills, experience: { ...e, projects: [...e.projects, row] } });
    return { message: savedMessage(row.name, merged.added, merged.updated) };
  });
}

/** DELETE …/roles/{id} (its projects stay, as side projects) and …/projects/{id}; idempotent. */
export function removeItem({ kind, id }: { kind: "role" | "project"; id: string }): Promise<void> {
  return mockWrite(() => {
    const e = scenario().experience;
    updateScenario({
      experience:
        kind === "role"
          ? {
              ...e,
              roles: e.roles.filter((r) => r.id !== id),
              projects: e.projects.map((p) => (p.roleId === id ? { ...p, roleId: null } : p)),
            }
          : { ...e, projects: e.projects.filter((p) => p.id !== id) },
    });
  });
}
