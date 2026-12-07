import type { ContentSource } from "./content-source";
import type { SkillOption } from "./user-skill";

/** POST /api/v1/users/{user_id}/custom-skill-drafts: a name, and what the user needs it for. */
export type CustomSkillDraftRequest = { name: string; note: string };

/** A skill the draft says to learn first, and why (checked against the skill graph). */
export type DraftPrerequisite = { skillId: string; name: string; reason: string };

/** The AI's proposal for a custom skill (or the labelled fallback), stored until it is added.
 * Nothing counts toward the gap until the user adds it. */
export type CustomSkillDraft = {
  draftId: string;
  name: string;
  source: ContentSource;
  /** Set when the AI failed and the draft comes from the skill graph and a template. */
  notice: string | null;
  description: string;
  placement: { label: string; reason: string };
  prerequisites: DraftPrerequisite[];
  hours: number;
  /** e.g. "About 6 hours · target level 3". */
  effortText: string;
  transferNote: string;
  /** 3–5 concrete items; they become the step's exercise checklist. */
  checklist: string[];
};

/** What the user wrote (or kept from the AI draft) for a custom skill: 2–5 checklist items. */
export type CustomSkillDetails = { description: string; checklist: string[] };

/** POST /api/v1/users/{user_id}/gap-items: a graph skill, or a custom one with its details and the
 * draft they started from, if any. */
/** The role, project or learned stack a skill is learned for (Experience → "Learn a skill"). */
export type LearnTarget = { kind: "role" | "project" | "stack"; id: string };

/** POST …/gap-items; with `learnFor`, the skill is linked to that role or project once learned. */
export type GapSkillAdd = SkillOption & {
  draftId?: string;
  learnFor?: LearnTarget;
} & Partial<CustomSkillDetails>;
