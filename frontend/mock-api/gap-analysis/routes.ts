// Mock only. The gap routes; an action on one skill maps to the URL the API will have.
import { previewGapChange, type GapPreviewRequest } from "./preview";
import type { GapSkillAdd } from "@/types";

import { route } from "../route";
import { draftCustomSkill } from "./customDraft";
import { addSkill, approveAllSuggestions, change, fetchGap, type GapAction } from "./handlers";
import { searchGapSkills } from "./search";
import { generatePath } from "./reviewPath";

const act = (action: GapAction) =>
  route("post", `/users/:id/gap/suggestions/:skill/${action}`, ({ params }) =>
    change({ skillId: params.skill ?? "", action }),
  );

export const gapRoutes = [
  route("get", "/users/:id/gap", ({ query }) => fetchGap(query.for)),
  route("get", "/users/:id/gap/addable", ({ query }) => searchGapSkills(query.q ?? "")),
  act("approve"),
  act("reject"),
  act("undo"),
  route("post", "/users/:id/gap/suggestions/approve-all", () => approveAllSuggestions()),
  route("post", "/users/:id/gap/items", ({ body }) => {
    const skill = body as Partial<GapSkillAdd> & { skillId: string };
    return skill.name
      ? addSkill(skill as GapSkillAdd)
      : change({ skillId: skill.skillId, action: "add" });
  }),
  // A dry run: what a gap edit would do to the built path, approved before it is saved.
  route("post", "/users/:id/gap/preview", ({ body }) =>
    previewGapChange(body as GapPreviewRequest),
  ),
  route("post", "/users/:id/gap/custom-skills/drafts", ({ body }) =>
    draftCustomSkill(body as Record<string, string>),
  ),
  route("delete", "/users/:id/gap/items/:skill", ({ params }) =>
    change({ skillId: params.skill ?? "", action: "remove" }),
  ),
  route("post", "/users/:id/path", () => generatePath()),
];
