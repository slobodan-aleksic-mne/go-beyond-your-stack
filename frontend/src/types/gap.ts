import type { ContentSource } from "./content-source";
import type { Distance } from "./onboarding";
import type { SkillTree } from "./skill-tree";

export type GapCardTone = "ready" | "locked" | "done" | "progress" | "partly" | "muted";

/** Where a skill sits in the API's learn-first order (AI, checked against prerequisites). */
export type GapPriority = { rank: number; label: string; reason: string };

/** The learn-first order as one line, who decided it, and how it was checked. */
export type GapOrder = { text: string; source: ContentSource; note: string };

export type GapCard = {
  skillId: string;
  name: string;
  xp: number;
  source: ContentSource;
  status: "in_gap" | "suggested" | "rejected";
  stateLabel: string;
  stateTone: GapCardTone;
  unlocks: string | null;
  carry: { from: string; to: string; text: string } | null;
  newConcept: string | null;
  level: { from: number; to: number; text: string };
  removable: boolean;
  reviewable: boolean;
  /** Null for done, suggested, rejected and capstone cards. */
  priority: GapPriority | null;
};

/** Stack goal: quest header, skill tree, cards per tier and the 'start here' pick. */
export type StackGap = {
  mode: "stack";
  editable: boolean;
  /** The path version shown; every edit sends it back, so a change made elsewhere is noticed. */
  version: number;
  quest: {
    title: string;
    /** For a role or project goal built on this stack, e.g. "Project · Order dashboard". */
    goalLabel?: string | null;
    tierLabel: string;
    tier: Distance;
    hours: number;
    xpTotal: number;
    xpEarned: number;
    xpPercent: number;
    headStart: number;
    estimate: string;
  };
  action: "generate" | "continue";
  /** Why some gap edits are off right now (path built, or the one removal used). */
  lockNote: string | null;
  /** Every skill missing for the goal, in learning order. */
  missing: { title: string; items: MissingSkill[] };
  tree: SkillTree;
  order: GapOrder | null;
  groups: { id: string; title: string; meta: string; cards: GapCard[] }[];
  startHere: { skillId: string; name: string; text: string } | null;
  addable: { skillId: string; name: string }[];
  /** A project goal's suggestions; null for a stack or role goal. */
  review: GapReview | null;
};

/** One row of the list: "Lv 1 → 3", "12 h", and where it comes from ("Elixir / Phoenix"). */
export type MissingSkill = {
  skillId: string;
  rank: number;
  name: string;
  level: string;
  hours: string;
  origin: string;
};

/** The skills suggested for a project: only approved ones join the gap and the path. */
export type GapReview = {
  text: string;
  /** Set when the AI was off or failed and the description's words decided. */
  notice: string | null;
  /** "2 to review · 1 approved". */
  counts: string;
  items: GapSuggestion[];
};

export type GapSuggestion = {
  skillId: string;
  name: string;
  /** Why the project needs it. */
  note: string;
  source: ContentSource;
  status: "suggested" | "approved" | "rejected";
};

export type EmptyGap = { mode: "empty"; title: string; text: string };

export type GapView = StackGap | EmptyGap;
