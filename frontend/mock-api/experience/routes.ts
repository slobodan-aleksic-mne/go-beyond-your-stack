// Mock only, deleted with mock-api/. The experience routes: roles, projects, links, CV import.
import type {
  CvApply,
  ProjectCreate,
  ProjectUpdate,
  RoleCreate,
  RoleUpdate,
  SkillOption,
} from "@/types";

import type { CvSource } from "../core/experience";
import { mockRead } from "../core/mode";
import { searchAllSkills } from "../core/skillSearch";
import { route, type MockRequest } from "../route";
import { applyCv, parseCv } from "./cv";
import { optionPage } from "../optionPage";
import { JOB_TITLES } from "./jobTitles";
import { roleOptions } from "./roleOptions";
import { fetchExperience } from "./read";
import { updateProject, updateRole } from "./update";
import { addProject, addRole, removeItem } from "./write";

/** GET /api/skills/search?q=&exclude=: the shared skill search, minus the skills already linked. */
function searchSkills(query: string, exclude: string[]): Promise<SkillOption[]> {
  return mockRead(() => searchAllSkills(query, { exclude: new Set(exclude) }), 120);
}

/** The uploaded file (multipart field "file"), or the sample CV when the form says so. */
export function cvSource(form: MockRequest["form"]): CvSource {
  const file = form?.files.file;
  return file ? { kind: "file", file } : { kind: "sample" };
}

const id = (params: Record<string, string>) => params.item ?? "";
const excluded = (q: MockRequest["query"]) => (q.exclude ? q.exclude.split(",") : []);

export const experienceRoutes = [
  route("get", "/job-titles", ({ query }) =>
    mockRead(
      () =>
        optionPage(
          JOB_TITLES.map((t) => ({ value: t, label: t })),
          query,
        ),
      150,
    ),
  ),
  route("get", "/users/:id/experience/role-options", ({ query }) =>
    mockRead(() => optionPage(roleOptions(), query), 150),
  ),
  route("get", "/skills/search", ({ query }) => searchSkills(query.q ?? "", excluded(query))),
  route("get", "/users/:id/experience", () => fetchExperience()),
  route("post", "/users/:id/experience/roles", ({ body }) => addRole(body as RoleCreate)),
  route("post", "/users/:id/experience/projects", ({ body }) => addProject(body as ProjectCreate)),
  route("put", "/users/:id/experience/roles/:item", ({ params, body }) =>
    updateRole({ ...(body as RoleUpdate), id: id(params) }),
  ),
  route("put", "/users/:id/experience/projects/:item", ({ params, body }) =>
    updateProject({ ...(body as ProjectUpdate), id: id(params) }),
  ),
  route("delete", "/users/:id/experience/roles/:item", ({ params }) =>
    removeItem({ kind: "role", id: id(params) }),
  ),
  route("delete", "/users/:id/experience/projects/:item", ({ params }) =>
    removeItem({ kind: "project", id: id(params) }),
  ),
  route("post", "/users/:id/cv/parse", ({ form }) => parseCv(cvSource(form)), true),
  route("post", "/users/:id/experience/import", ({ body }) => applyCv(body as CvApply)),
];
