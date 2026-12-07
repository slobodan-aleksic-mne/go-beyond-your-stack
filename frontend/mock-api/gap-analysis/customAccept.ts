// Mock only, deleted with mock-api/. The custom skill part of POST …/gap-items: validate the
// description and 2–5 checklist items, then store them as the skill's draft. Starting from an AI
// draft keeps its placement and notes; written from scratch, the graph template fills them in.
import { ApiError } from "@/api/client";
import type { CustomSkillDraft, GapSkillAdd } from "@/types";

import { scenario, updateScenario } from "../core/scenario";
import { context, fill, table } from "./customDraft";

const ITEM_MAX = 120;

function validate(skill: GapSkillAdd): { description: string; checklist: string[] } {
  const description = (skill.description ?? "").trim();
  const checklist = (skill.checklist ?? []).map((c) => c.trim()).filter(Boolean);
  const fields: Record<string, string> = {};
  if (!description || description.length > 2000)
    fields.description = "Describe the skill in 1 to 2,000 characters.";
  if (checklist.length < 2 || checklist.length > 5)
    fields.checklist = "Add 2 to 5 checklist items.";
  else if (checklist.some((c) => c.length > ITEM_MAX))
    fields.checklist = `Keep each item under ${ITEM_MAX} characters.`;
  if (Object.keys(fields).length)
    throw new ApiError(422, "Check the description and the checklist.", fields);
  return { description, checklist };
}

/** Stores the custom skill's details; returns the id of the draft that now holds them. */
export function acceptCustom(skill: GapSkillAdd): string {
  const name = skill.name.trim().replace(/\s+/g, " ");
  if (!name || name.length > 80)
    throw new ApiError(422, "Name the skill in 1 to 80 characters.", {
      name: "Name the skill in 1 to 80 characters.",
    });
  const details = validate(skill);
  const from = skill.draftId ? scenario().customDrafts[skill.draftId] : undefined;
  if (skill.draftId && !from) throw new ApiError(404, "That draft is gone. Draft it again.");
  const template = table._fallback;
  if (!template) throw new ApiError(500, "Something went wrong on our side.");
  const edited =
    !from ||
    from.description !== details.description ||
    from.checklist.join("\n") !== details.checklist.join("\n");
  const base = from ?? { ...fill(template, { ...context(""), name }), notice: null };
  const draft: CustomSkillDraft = {
    ...base,
    ...details,
    draftId: from?.draftId ?? `draft-${crypto.randomUUID()}`,
    name,
    // Written or changed by the user: their words, labelled as theirs.
    source: edited ? "user" : (from?.source ?? "user"),
    notice: null,
  };
  updateScenario({ customDrafts: { ...scenario().customDrafts, [draft.draftId]: draft } });
  return draft.draftId;
}
