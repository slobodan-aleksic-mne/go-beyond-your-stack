// Mock read of the experience card: the stored roles and projects, linked to the profile's skills.
import { linkedOf, period, projectContext, projectYears } from "../core/experience";
import { PATH_PROJECT } from "../core/learned";
import { mockRead } from "../core/mode";
import { scenario, type StoredProject, type StoredRole } from "../core/scenario";
import { recordFinishedGoal } from "../progress/finish";
import { learningOf } from "./learn";
import { stacksLearned } from "./stacks";
import type { Experience, ExperienceProject, ExperienceRole } from "@/types";

/** Profile skills and levels set on finished path steps, so a finished goal's links show. */
const owned = () =>
  new Map([
    ...Object.entries(scenario().learnedLevels),
    ...scenario().skills.map((s): [string, number] => [s.skillId, s.level]),
  ]);

const roleView = (r: StoredRole, projects: StoredProject[]): ExperienceRole => ({
  id: r.id,
  title: r.title,
  company: r.company,
  period: period(r.startYear, r.endYear),
  current: r.endYear === null,
  startYear: r.startYear,
  endYear: r.endYear,
  skills: linkedOf(r.skills, owned()),
  learning: learningOf("role", r.id),
  projects: projects
    .filter((p) => p.roleId === r.id)
    .map((p) => ({
      id: p.id,
      name: p.name,
      summary: p.summary,
      startYear: projectYears(p, [r]).startYear,
      endYear: projectYears(p, [r]).endYear,
      skills: linkedOf(p.skills, owned()),
    })),
});

const projectView = (
  { fromPath, ...p }: StoredProject,
  roles: StoredRole[],
): ExperienceProject => ({
  ...p,
  ...projectYears(p, roles),
  roleId: p.roleId ?? null,
  context: projectContext(p, roles),
  skills: linkedOf(p.skills, owned()),
  origin: fromPath ? PATH_PROJECT : null,
  learning: learningOf("project", p.id),
});

/** GET /api/v1/users/{user_id}/roles and …/projects: roles newest first (current first), then projects. */
export function fetchExperience(): Promise<Experience> {
  return mockRead(() => {
    // Mock catch-up: paths finished before goals joined experience on the last step.
    recordFinishedGoal();
    const e = scenario().experience;
    const roles = [...e.roles].sort(
      (a, b) => (b.endYear ?? 9999) - (a.endYear ?? 9999) || b.startYear - a.startYear,
    );
    const n = e.roles.length;
    const m = e.projects.length;
    return {
      roles: roles.map((r) => roleView(r, e.projects)),
      projects: e.projects.map((p) => projectView(p, e.roles)),
      stacks: stacksLearned(owned()),
      importNote: e.importedFrom
        ? `Imported from ${e.importedFrom} · ${n} ${n === 1 ? "role" : "roles"}, ${m} ${m === 1 ? "project" : "projects"}`
        : null,
    };
  });
}
