// Mock edits of a role or a project. Linked skills join or raise the profile the same way as on
// create; unlinking a skill only removes the link, never the skill from the profile.
import { ApiError } from "@/api/client";
import { mockWrite } from "../core/mode";
import { scenario, updateScenario } from "../core/scenario";
import type { ExperienceSaved, ProjectUpdate, RoleUpdate } from "@/types";

import { datedLinks, mergeSkills, savedMessage } from "./profileSkills";
import { jobTitleOf } from "./jobTitles";
import { checkProject, checkRole, fail, links, projectRow } from "./validate";

const GONE = "This was removed in another tab. Close the dialog to see the latest list.";

/** PUT /api/users/{id}/experience/roles/{role}: fields, skills and projects, in one transaction. */
export function updateRole(role: RoleUpdate): Promise<ExperienceSaved> {
  return mockWrite(() => {
    const e = scenario().experience;
    if (!e.roles.some((r) => r.id === role.id)) throw new ApiError(404, GONE);
    const fields: Record<string, string> = {};
    checkRole(fields, role);
    if (role.projects.length > 10) fields.projects = "Add at most 10 projects per role.";
    if (!fields.startYear && !fields.endYear)
      role.projects.forEach((p, i) => checkProject(fields, p, `projects.${i}.`, role));
    fail(fields);
    // An id of this role's project is an edit; anything else is a new project.
    const mine = new Set(e.projects.filter((p) => p.roleId === role.id).map((p) => p.id));
    const pathMade = new Set(e.projects.filter((p) => p.fromPath).map((p) => p.id));
    const projects = role.projects.map((p) =>
      p.id && mine.has(p.id)
        ? { ...projectRow(p, role.id), id: p.id, fromPath: pathMade.has(p.id) || undefined }
        : projectRow(p, role.id),
    );
    const row = {
      id: role.id,
      title: jobTitleOf(role.title) ?? role.title.trim(),
      company: role.company.trim(),
      startYear: role.startYear,
      endYear: role.endYear,
      skills: links(role.skills),
    };
    const merged = mergeSkills(datedLinks(role, ...role.projects));
    updateScenario({
      skills: merged.skills,
      experience: {
        ...e,
        roles: e.roles.map((r) => (r.id === role.id ? row : r)),
        projects: [...e.projects.filter((p) => p.roleId !== role.id), ...projects],
      },
    });
    return { message: savedMessage(row.title, merged.added, merged.updated, "saved") };
  });
}

/** PUT /api/users/{id}/experience/projects/{project}: fields, role and skill links. */
export function updateProject(project: ProjectUpdate): Promise<ExperienceSaved> {
  return mockWrite(() => {
    const e = scenario().experience;
    if (!e.projects.some((p) => p.id === project.id)) throw new ApiError(404, GONE);
    const fields: Record<string, string> = {};
    const role = e.roles.find((r) => r.id === project.roleId);
    checkProject(fields, project, "", role);
    if (project.roleId && !role) fields.roleId = "This role no longer exists. Pick another one.";
    fail(fields);
    const row = {
      id: project.id,
      name: project.name.trim(),
      summary: project.summary.trim(),
      startYear: project.startYear,
      endYear: project.endYear,
      roleId: project.roleId,
      skills: links(project.skills),
      // Edits keep where it came from.
      fromPath: e.projects.find((p) => p.id === project.id)?.fromPath,
    };
    const merged = mergeSkills(datedLinks(project));
    updateScenario({
      skills: merged.skills,
      experience: { ...e, projects: e.projects.map((p) => (p.id === project.id ? row : p)) },
    });
    return { message: savedMessage(row.name, merged.added, merged.updated, "saved") };
  });
}
