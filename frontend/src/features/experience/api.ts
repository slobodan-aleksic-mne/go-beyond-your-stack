import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { command, query, request, send, userUrl } from "@/api/client";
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
  SkillOption,
} from "@/types";

const item = (kind: "role" | "project", id: string) =>
  `/experience/${kind}s/${encodeURIComponent(id)}`;

/** GET /api/users/{id}/experience: roles newest first (current first), then projects. */
export const useExperience = (userId: string) =>
  useQuery({
    queryKey: keys.experience(userId),
    queryFn: () => request<Experience>(userUrl(userId, "/experience")),
  });

/** GET /api/skills/search?q=&exclude=: graph skills to link, then "add as custom". */
export function useLinkSkillSearch(q: string, exclude: string[]) {
  return useQuery({
    queryKey: keys.skillSearch(`link:${exclude.join(",")}`, q),
    queryFn: () =>
      request<SkillOption[]>(`/api/skills/search${query({ q, exclude: exclude.join(",") })}`),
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

/** POST /api/users/{id}/experience/roles: the role, its skills and its projects in one transaction. */
export const useAddRole = (userId: string) =>
  useExperienceWrite(userId, (role: RoleCreate) =>
    request<ExperienceSaved>(userUrl(userId, "/experience/roles"), send("POST", role)),
  );
/** POST /api/users/{id}/experience/projects: in a role, or a side project. */
export const useAddProject = (userId: string) =>
  useExperienceWrite(userId, (project: ProjectCreate) =>
    request<ExperienceSaved>(userUrl(userId, "/experience/projects"), send("POST", project)),
  );
/** PUT …/experience/roles/{role}: fields, skills and projects, in one transaction. */
export const useUpdateRole = (userId: string) =>
  useExperienceWrite(userId, (role: RoleUpdate) =>
    request<ExperienceSaved>(userUrl(userId, item("role", role.id)), send("PUT", role)),
  );
/** PUT …/experience/projects/{project}: fields, role and skill links. */
export const useUpdateProject = (userId: string) =>
  useExperienceWrite(userId, (project: ProjectUpdate) =>
    request<ExperienceSaved>(userUrl(userId, item("project", project.id)), send("PUT", project)),
  );
/** DELETE …/roles/{id} (its projects stay, as side projects) and …/projects/{id}; idempotent. */
export const useRemoveExperience = (userId: string) =>
  useExperienceWrite(userId, ({ kind, id }: { kind: "role" | "project"; id: string }) =>
    command(userUrl(userId, item(kind, id)), send("DELETE")),
  );

/** POST /api/users/{id}/cv/parse (multipart): at most one LLM call; nothing is written. */
export function useParseCv() {
  const { userId } = usePageUser();
  return useMutation({
    mutationFn: (src: CvSourceFile) =>
      request<CvImport>(userUrl(userId, "/cv/parse"), { method: "POST", body: cvForm(src) }),
  });
}

/** POST /api/users/{id}/experience/import: the ticked items in one transaction; levels never drop. */
export const useApplyCv = (userId: string) =>
  useExperienceWrite(userId, (apply: CvApply) =>
    command(userUrl(userId, "/experience/import"), send("POST", apply)),
  );
