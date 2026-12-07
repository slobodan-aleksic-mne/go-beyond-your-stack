// Mock only, deleted with mock-api/. The experience routes: job titles, roles and projects.
import type { ProjectCreate, ProjectUpdate, RoleCreate, RoleUpdate } from "@/types";

import { mockRead } from "../core/mode";
import { created, route } from "../route";
import { optionPage } from "../optionPage";
import { JOB_TITLES } from "./jobTitles";
import { fetchExperience } from "./read";
import { updateProject, updateRole } from "./update";
import { addProject, addRole, removeItem } from "./write";

const id = (params: Record<string, string>) => params.item ?? "";

export const experienceRoutes = [
  route("get", "/v1/job-titles", ({ query }) =>
    mockRead(
      () =>
        optionPage(
          JOB_TITLES.map((t) => ({ value: t, label: t })),
          query,
        ),
      150,
    ),
  ),
  // Roles newest first (current first); projects with stacks learned.
  route("get", "/v1/users/:id/roles", () => fetchExperience().then((e) => ({ items: e.roles }))),
  route("get", "/v1/users/:id/projects", () =>
    fetchExperience().then((e) => ({ items: e.projects, stacks: e.stacks })),
  ),
  created("/v1/users/:id/roles", ({ body }) => addRole(body as RoleCreate)),
  created("/v1/users/:id/projects", ({ body }) => addProject(body as ProjectCreate)),
  route("put", "/v1/users/:id/roles/:item", ({ params, body }) =>
    updateRole({ ...(body as RoleUpdate), id: id(params) }),
  ),
  route("put", "/v1/users/:id/projects/:item", ({ params, body }) =>
    updateProject({ ...(body as ProjectUpdate), id: id(params) }),
  ),
  route("delete", "/v1/users/:id/roles/:item", ({ params }) =>
    removeItem({ kind: "role", id: id(params) }),
  ),
  route("delete", "/v1/users/:id/projects/:item", ({ params }) =>
    removeItem({ kind: "project", id: id(params) }),
  ),
];
