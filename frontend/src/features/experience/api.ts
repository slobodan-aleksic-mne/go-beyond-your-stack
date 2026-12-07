import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { API, command, query, request, send, userUrl } from "@/api/client";
import { cvForm } from "@/api/cvForm";
import { journeyKeys, keys } from "@/api/keys";
import { usePageUser } from "@/hooks/usePageUser";
import type {
  CvApply,
  CvImport,
  CvSourceFile,
  Experience,
  ExperienceSaved,
  ProjectCreate,
  ProjectUpdate,
  RoleCreate,
  RoleUpdate,
  OptionPageOf,
  SkillOption,
} from "@/types";

const item = (kind: "role" | "project", id: string) => `/${kind}s/${encodeURIComponent(id)}`;

type RoleList = { items: Experience["roles"]; importNote: string | null };
type ProjectList = { items: Experience["projects"]; stacks: Experience["stacks"] };

/** GET …/roles (newest first, current first, with the CV import note) and …/projects (with the
 * stacks learned), shown together as the Experience card. */
export const useExperience = (userId: string) =>
  useQuery({
    queryKey: keys.experience(userId),
    queryFn: async (): Promise<Experience> => {
      const [roles, projects] = await Promise.all([
        request<RoleList>(userUrl(userId, "/roles")),
        request<ProjectList>(userUrl(userId, "/projects")),
      ]);
      return {
        roles: roles.items,
        projects: projects.items,
        stacks: projects.stacks,
        importNote: roles.importNote,
      };
    },
  });

/** GET /api/v1/skills?q=&exclude=: graph skills to link, then "add as custom". */
export function useLinkSkillSearch(q: string, exclude: string[]) {
  return useQuery({
    queryKey: keys.skillSearch(`link:${exclude.join(",")}`, q),
    queryFn: () =>
      request<OptionPageOf<SkillOption>>(
        `${API}/skills${query({ q, exclude: exclude.join(",") || undefined })}`,
      ).then((p) => p.items),
    enabled: q.trim().length > 0,
    placeholderData: (previous) => previous,
  });
}

/** Experience writes add or raise profile skills and their links, so skill rows refresh too. */
function useExperienceWrite<T, R>(userId: string, fn: (input: T) => Promise<R>) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: fn,
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: keys.experience(userId) });
      // Skills decide the gap, head start and carry-over, so every journey view refreshes.
      journeyKeys.forEach((queryKey) => void client.invalidateQueries({ queryKey }));
    },
  });
}

/** POST /api/v1/users/{user_id}/roles: the role, its skills and its projects in one transaction. */
export const useAddRole = (userId: string) =>
  useExperienceWrite(userId, (role: RoleCreate) =>
    request<ExperienceSaved>(userUrl(userId, "/roles"), send("POST", role)),
  );
/** POST /api/v1/users/{user_id}/projects: in a role, or a side project. */
export const useAddProject = (userId: string) =>
  useExperienceWrite(userId, (project: ProjectCreate) =>
    request<ExperienceSaved>(userUrl(userId, "/projects"), send("POST", project)),
  );
/** PUT …/roles/{role_id}: fields, skills and projects, in one transaction. */
export const useUpdateRole = (userId: string) =>
  useExperienceWrite(userId, (role: RoleUpdate) =>
    request<ExperienceSaved>(userUrl(userId, item("role", role.id)), send("PUT", role)),
  );
/** PUT …/projects/{project_id}: fields, role and skill links. */
export const useUpdateProject = (userId: string) =>
  useExperienceWrite(userId, (project: ProjectUpdate) =>
    request<ExperienceSaved>(userUrl(userId, item("project", project.id)), send("PUT", project)),
  );
/** DELETE …/roles/{role_id} (its projects stay, as side projects) and …/projects/{project_id}. */
export const useRemoveExperience = (userId: string) =>
  useExperienceWrite(userId, ({ kind, id }: { kind: "role" | "project"; id: string }) =>
    command(userUrl(userId, item(kind, id)), send("DELETE")),
  );

/** POST /api/v1/cv-analyses (multipart) for the user's profile: at most one LLM call; nothing
 * is written. */
export function useParseCv() {
  const { userId } = usePageUser();
  return useMutation({
    mutationFn: (src: CvSourceFile) =>
      request<CvImport>(`${API}/cv-analyses`, { method: "POST", body: cvForm(src, { userId }) }),
  });
}

/** POST /api/v1/users/{user_id}/cv-imports: the ticked items in one transaction; levels never drop. */
export const useApplyCv = (userId: string) =>
  useExperienceWrite(userId, (apply: CvApply) =>
    command(userUrl(userId, "/cv-imports"), send("POST", apply)),
  );
