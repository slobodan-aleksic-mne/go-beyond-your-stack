import type { ContentSource } from "./content-source";

export type PathStepStatus = "done" | "in_progress" | "up_next" | "locked";

export type PathStep = {
  skillId: string;
  name: string;
  status: PathStepStatus;
  statusLine: string;
  lockNote: string | null;
  source: ContentSource;
  xp: number;
  canMarkDone: boolean;
  /** Why the step sits here in the order (the same reason the Gap page shows); null when done. */
  reason: string | null;
};

/** This week and next from the user's hours per week, in path order. */
export type WeekPlan = {
  hoursPerWeek: number;
  weeks: {
    label: string;
    hours: number;
    items: { skillId: string; name: string; text: string }[];
  }[];
  later: string;
};

/** One point on Path's timeline: skills the user already has that lead to this path (root first),
 * then the path's steps and the capstone. Only steps open on click. */
export type TimelineItem = {
  id: string;
  name: string;
  caption: string;
  state: "known" | "done" | "current" | "locked" | "goal";
  /** Its group label: "You have", "Tier 1", "Tier 2", "Capstone". */
  group: string;
  isStep: boolean;
};

/** GET /api/v1/users/{user_id}/paths/{path_id}: one path version and its view. */
export type Path = PathView & { id: string };

/** GET /api/v1/users/{user_id}/paths: every version, the latest active. */
export type PathList = { items: { id: string; versionNumber: number; isActive: boolean }[] };

/** A path version as the screens show it. Every number comes from the API. */
export type PathView = {
  versionNumber: number;
  goalTitle: string;
  updated: string;
  orderSource: ContentSource;
  notesSource: ContentSource;
  summary: {
    doneSteps: number;
    totalSteps: number;
    stepsPercent: number;
    xpEarned: number;
    xpTotal: number;
    xpPercent: number;
    hoursLeft: number;
    weeksLeft: string;
    hoursPerWeek: number;
  };
  continueStep: { skillId: string; label: string } | null;
  /** e.g. "Your path changed just now: version 2 → 3."; null once seen on Progress. */
  changeNote: string | null;
  /** Null when every step is done. */
  weekPlan: WeekPlan | null;
  /** Tiers with at least one step (the capstone always). */
  tiers: { id: string; title: string; meta: string; steps: PathStep[] }[];
  /** Empty for a path the API has no timeline for. */
  timeline: TimelineItem[];
};
