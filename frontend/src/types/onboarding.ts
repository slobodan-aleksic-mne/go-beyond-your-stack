import type { GoalType } from "./goal";
import type { SkillOption } from "./user-skill";

export type Distance = "close" | "medium" | "far";
/** A goal stack: what is sent back (`value`), its name, what it is, its skills, and "Far · 35% head
 * start"; `depth` is 1 for a framework listed under its language. */
export type StackOption = {
  value: string;
  label: string;
  description: string;
  detail: string;
  hint?: string;
  depth: number;
};

/** GET /api/v1/onboarding-options: stacks from STACK_TIERS, roles and quick-add skills. */
export type OnboardingOptions = {
  /** Example descriptions that fill the project box. */
  projectExamples: string[];
  minSkills: number;
};

export type DraftSkill = { skillId: string; name: string; years: number; level: number };

export type DraftGoal =
  | { type: "stack"; stackId: string }
  | { type: "role"; roleId: string; stackId?: string }
  | { type: "project"; description: string; stackId?: string };

/** What the wizard has collected; sent once as POST /api/v1/users. */
export type OnboardingDraft = {
  name: string;
  homeStack: string;
  skills: DraftSkill[];
  goal: DraftGoal | null;
  /** Steps the user confirmed with Continue or Done (UI state the check needs). */
  confirmed: WizardStepId[];
};

export type WizardStepId = "name" | "home" | "skills" | "goal";

/** POST /api/v1/onboarding-checks → per-step status and summaries, from the API's validation. */
export type OnboardingCheck = {
  steps: { id: WizardStepId; done: boolean; summary: string }[];
  doneCount: number;
  percent: number;
  canAnalyze: boolean;
  readyText: string;
  goalType: GoalType | null;
  errors: FieldErrors;
  quickAdd: SkillOption[];
  addedText: string;
  /** Every target stack for the draft's home stack (STACK_TIERS), sorted close, medium, far. */
  goalStacks: StackOption[];
};

/** 422 body: one message per field, shown next to it. */
export type FieldErrors = Partial<Record<string, string>>;
