import type { ContentSource } from "./content-source";

export type CodeSample = { label: string; code: string };
export type Resource = {
  kind: "video" | "docs" | "guide";
  meta: string;
  title: string;
  url: string;
};

/** One section of the AI's longer lesson for a step. */
export type LessonSection = { title: string; text: string };

/** A fixed "explain more" action the AI answers for a step (never free text). */
export type ExplainKind = "home" | "example" | "mistakes";
export type ExplainAction = { kind: ExplainKind; label: string };

/** POST …/skills/{skill_id}/explanations: the AI's answer, cached per step and kind. */
export type ExplainAnswer = {
  kind: ExplainKind;
  title: string;
  text: string;
  source: ContentSource;
};

/** Generated once per skill and target level and cached; a template when the AI fails. */
export type StepContent = {
  skillId: string;
  why: string;
  notice: string | null;
  transfer: {
    title: string;
    source: ContentSource;
    text: string;
    /** One line for Path's overview (the note's first sentence); the full note is on Progress. */
    hint: string;
    code: { from: CodeSample; to: CodeSample } | null;
  };
  exercise: { prompt: string; items: string[] };
  resources: Resource[];
  doneHint: string;
  /** The AI's longer lesson; null when the AI is off or fails (the template note stands alone). */
  lesson: LessonSection[] | null;
  /** The "explain more" actions; empty when the AI is off. */
  explain: ExplainAction[];
};

/** The exercise checklist; the API decides when Mark as done unlocks. */
export type Checklist = { checked: boolean[]; countText: string; canMarkDone: boolean };
