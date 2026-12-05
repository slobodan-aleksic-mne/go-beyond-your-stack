import type { ContentSource } from "./content-source";
import type { SkillSource } from "./skill";

/** Suggestions start as `suggested`; only `approved` ones count toward the gap and the path. */
export type SuggestionStatus = "suggested" | "approved" | "rejected";

export type GapItem = {
  skillId: string;
  name: string;
  source: SkillSource;
  status: SuggestionStatus;
  /** The user's current level, or null when they don't have the skill. */
  currentLevel: number | null;
  targetLevel: number;
  reason: string;
};

/** Items arrive in display order. */
export type GapView = {
  goalId: string;
  source: ContentSource;
  items: GapItem[];
};

export type GapSkillAdd = {
  skillId: string;
  targetLevel: number;
};
