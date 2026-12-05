import type { ContentSource } from "./content-source";

/** Generated once per skill + target level and cached; a template is the fallback. */
export type StepContent = {
  skillId: string;
  targetLevel: number;
  objectives: string[];
  exercise: string;
  completionCriteria: string[];
  /** Explains the new skill through skills the user already has. */
  transferNote: string;
  source: ContentSource;
};
