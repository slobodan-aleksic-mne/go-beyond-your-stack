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

/** A group of gap items. The API decides the groups and their order. */
export type GapGroup = {
  id: string;
  title: string;
  description: string;
  items: GapItem[];
};

/** Groups and items arrive in display order. */
export type GapView = {
  goalId: string;
  source: ContentSource;
  groups: GapGroup[];
};

export type GapSkillAdd = {
  skillId: string;
  targetLevel: number;
};

/** Creates a custom skill and adds it to the gap in one call; the API validates the name. */
export type GapCustomSkillAdd = {
  name: string;
  targetLevel: number;
};
