import type { HomeStackOffer, PathChange } from "./progress";
import type { ContentSource } from "./content-source";
import type { Distance } from "./onboarding";

export type GoalType = "stack" | "role" | "project";

/** The Profile goal card. Every number and sentence comes from the API. */
export type GoalCard = {
  typeLabel: string;
  title: string;
  distance: Distance | null;
  /** "Path version 2", or "No learning path yet". */
  progressLabel: string;
  /** "3 of 7 steps"; null before there is a path. */
  progressCount: string | null;
  progressPercent: number;
  /** "Next: Phoenix routing & controllers · about 3 weeks left". */
  nextText: string;
  /** Null once the goal is finished: the change-goal button becomes the one action. */
  primary: { label: string; to: string } | null;
  /** "Change goal", or "Choose your next goal" once the goal is finished. */
  changeLabel?: string;
  carryOver: CarryOver;
};

/** One goal (GET /api/v1/users/{user_id}/goals): its card, whether it is active, its built path
 * (null before one is generated) and, once finished, where it was saved. */
export type Goal = GoalCard & {
  id: string;
  isActive: boolean;
  pathId: string | null;
  finished: { title: string; text: string; savedIn: string } | null;
};

/** The user's goals, newest first (the active one, or the one just finished). */
export type GoalList = { items: Goal[]; homeStackOffer: HomeStackOffer | null };

/** What the user's skills cover: "from → to" pairs and the head start, or a sentence. */
export type CarryOver = {
  headStart: string | null;
  items: { from: string; to: string }[];
  text: string | null;
};

export type GoalChoice =
  | { type: "stack"; stackId: string }
  /** A general role ("Backend Engineer") done in a goal stack the user picks. */
  | { type: "role"; roleId: string; stackId?: string }
  | { type: "project"; description: string; stackId?: string };

/** POST /api/v1/users/{user_id}/goal-previews: a dry run of what the next path version keeps and changes. */
export type GoalPreview = {
  isCurrent: boolean;
  versionText: string;
  rows: { kind: "kept" | "add" | "remove" | "history"; text: string }[];
  /** The same impact as chips (stays done, what changes, what comes next); null when the API
   * has only the rows for this goal. */
  change?: PathChange | null;
};

/** One stack the AI (or the fallback) suggests for a project, with its one-line reason. */
export type StackSuggestion = {
  stackId: string;
  label: string;
  /** Null when there is no home stack to measure from. */
  distance: Distance | null;
  reason: string;
  /** The top pick, selected by default. */
  best: boolean;
};

/** POST /api/v1/stack-suggestions: up to three stacks for a project, and every other stack. */
export type StackSuggestions = {
  source: ContentSource;
  /** Set when the AI failed and the stacks were matched by keywords. */
  notice: string | null;
  stacks: StackSuggestion[];
  others: { stackId: string; label: string }[];
};
