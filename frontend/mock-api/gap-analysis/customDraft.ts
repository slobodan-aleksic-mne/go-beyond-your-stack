// Mock only, deleted with mock-api/. POST …/gap/custom-skills/drafts: the AI's proposal for a
// custom skill (one LLM call in the API), or the labelled fallback from the skill graph and a
// template. Known names have a precomputed draft; any other name fills the template.
import { ApiError } from "@/api/client";
import type { CustomSkillDraft, CustomSkillDraftRequest } from "@/types";

import { llmMode, mockWrite } from "../core/mode";
import { familyOf, scenario, updateScenario } from "../core/scenario";
import { specOf } from "../core/stacks/edits";
import drafts from "./mocks/custom-drafts.json";

export type DraftBody = Omit<CustomSkillDraft, "draftId" | "name" | "source" | "notice">;
export const table = drafts as unknown as Record<string, DraftBody>;

const NOTICE =
  "AI coach unavailable. This draft comes from the skill graph and a template; review it before adding.";
const ELIXIR_BASICS = { id: "elixir", name: "Elixir syntax & pattern matching" };

/** The words the template needs for the active goal. */
export function context(note: string): Record<string, string> {
  const s = scenario();
  const spec = specOf(familyOf(s.goal));
  const first = spec?.skills.find((k) => k.tier === 1);
  const basics = first ? { id: first.id, name: first.name } : ELIXIR_BASICS;
  return {
    target: spec?.target ?? "Elixir / Phoenix",
    home: s.user?.homeStack || "your home stack",
    basics: basics.name,
    basicsId: basics.id,
    note: note ? ` — ${note.replace(/[.\s]+$/, "")}` : "",
  };
}

export const fill = <T>(value: T, words: Record<string, string>): T =>
  JSON.parse(
    JSON.stringify(value).replace(/\{(\w+)\}/g, (all, key: string) =>
      JSON.stringify(words[key] ?? all).slice(1, -1),
    ),
  ) as T;

/** POST /api/users/{id}/gap/custom-skills/drafts. */
export function draftCustomSkill(
  body: Partial<CustomSkillDraftRequest>,
): Promise<CustomSkillDraft> {
  return mockWrite(() => {
    const name = (body.name ?? "").trim().replace(/\s+/g, " ");
    const note = (body.note ?? "").trim();
    if (!name || name.length > 80)
      throw new ApiError(422, "Name the skill in 1 to 80 characters.", {
        name: "Name the skill in 1 to 80 characters.",
      });
    if (note.length > 2000)
      throw new ApiError(422, "Keep the note under 2,000 characters.", {
        note: "Keep the note under 2,000 characters.",
      });
    const failing = llmMode() === "failing";
    const elixir = familyOf(scenario().goal) === "elixir";
    const known = elixir ? table[name.toLowerCase()] : undefined;
    const fresh = !scenario().user?.homeStack;
    const base = failing ? table._fallback : (known ?? (fresh ? table._aiFresh : table._ai));
    if (!base) throw new ApiError(500, "Something went wrong on our side.");
    const draft: CustomSkillDraft = {
      ...fill(base, { ...context(note), name }),
      draftId: `draft-${crypto.randomUUID()}`,
      name,
      source: failing ? "fallback" : "ai",
      notice: failing ? NOTICE : null,
    };
    updateScenario({ customDrafts: { ...scenario().customDrafts, [draft.draftId]: draft } });
    return draft;
  }, 900);
}

/** The stored draft a custom skill was added with, if any. */
export const draftOf = (draftId: string | undefined): CustomSkillDraft | undefined =>
  draftId ? scenario().customDrafts[draftId] : undefined;
