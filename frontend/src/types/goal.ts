export type GoalKind = "role" | "project" | "stack";

/** Distance from the user's home stack, from STACK_TIERS.md. */
export type StackTier = "close" | "medium" | "far";

export type GoalCreate = {
  kind: GoalKind;
  title: string;
  description: string | null;
  targetStack: string | null;
};

export type Goal = GoalCreate & {
  id: string;
  /** Decided by the API; null when the goal is not a stack. */
  tier: StackTier | null;
};
