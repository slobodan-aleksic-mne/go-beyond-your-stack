// Mock only, deleted with mock-api/. The progress routes: the path's progress report, the
// checklist, completions and the path-change notice.
import { ApiError } from "@/api/client";

import { route, created } from "../route";
import { fetchProgress } from "./read";
import { fetchChecklist, markDone, seePathChange, setItem } from "./steps";

const skill = (params: Record<string, string>) => params.skill ?? "";

/** PATCH …/paths/{path_id}: the one field a client changes, { isChangeSeen: true }. */
function updatePath(body: unknown): Promise<void> {
  if ((body as { isChangeSeen?: unknown } | null)?.isChangeSeen !== true)
    return Promise.reject(new ApiError(422, "Only isChangeSeen: true can be set."));
  return seePathChange();
}

export const progressRoutes = [
  route("get", "/v1/users/:id/paths/:path/progress-reports", () =>
    fetchProgress().then((r) => ({ items: [r] })),
  ),
  route("patch", "/v1/users/:id/paths/:path", ({ params, body }) =>
    updatePath(body).then(() => ({ id: params.path ?? "", isChangeSeen: true })),
  ),
  created("/v1/users/:id/skills/:skill/completions", ({ params }) =>
    markDone(skill(params)).then(() => ({ skillId: skill(params) })),
  ),
  route("get", "/v1/users/:id/skills/:skill/checklist-items", ({ params }) =>
    fetchChecklist(skill(params)),
  ),
  route("put", "/v1/users/:id/skills/:skill/checklist-items/:item", ({ params, body }) => {
    const isDone = (body as { isDone: boolean } | null)?.isDone as boolean;
    return setItem(skill(params), Number(params.item), isDone).then(() => ({
      id: params.item ?? "",
      isDone,
    }));
  }),
];
