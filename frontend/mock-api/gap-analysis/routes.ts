// Mock only. The gap routes (gap-items, gap-previews, custom-skill-drafts) and building the path.
import { ApiError } from "@/api/client";
import type { GapSkillAdd } from "@/types";

import { previewGapChange, type GapPreviewRequest } from "./preview";
import { created, route } from "../route";
import { draftCustomSkill } from "./customDraft";
import { addSkill, change, fetchGap, type GapAction } from "./handlers";
import { generatePath } from "./reviewPath";

/** PATCH …/gap-items/{item_id} { status }: approve, reject, or back to suggested (undo). */
const ACTIONS: Partial<Record<string, GapAction>> = {
  approved: "approve",
  rejected: "reject",
  suggested: "undo",
};

function setStatus(skillId: string, body: unknown) {
  const action = ACTIONS[(body as { status?: string } | null)?.status ?? ""];
  if (!action) throw new ApiError(422, "Set status to approved, rejected or suggested.");
  return change({ skillId, action });
}

export const gapRoutes = [
  route("get", "/v1/users/:id/gap-items", ({ query }) => fetchGap(query.for)),
  created("/v1/users/:id/gap-items", ({ body }) => {
    const skill = body as Partial<GapSkillAdd> & { skillId: string };
    return skill.name
      ? addSkill(skill as GapSkillAdd)
      : change({ skillId: skill.skillId, action: "add" });
  }),
  route("patch", "/v1/users/:id/gap-items/:item", ({ params, body }) =>
    setStatus(params.item ?? "", body),
  ),
  route("delete", "/v1/users/:id/gap-items/:item", ({ params }) =>
    change({ skillId: params.item ?? "", action: "remove" }),
  ),
  // A dry run: what a gap edit would do to the built path, approved before it is saved.
  route("post", "/v1/users/:id/gap-previews", ({ body }) =>
    previewGapChange(body as GapPreviewRequest),
  ),
  route("post", "/v1/users/:id/custom-skill-drafts", ({ body }) =>
    draftCustomSkill(body as Record<string, string>),
  ),
  created("/v1/users/:id/paths", () => generatePath()),
];
