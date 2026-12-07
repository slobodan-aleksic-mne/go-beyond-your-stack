import type { LearnTarget } from "./custom-skill";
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

export type GapNotice = { text: string; pickStack: boolean };

/** Stack goal: quest header, skill tree, cards per tier and the 'start here' pick. */
/** GET …/gap?for=…: the banner while adding skills to learn for a role or project. */
export type LearnForView = LearnTarget & { name: string; text: string };

export type StackGap = {
  mode: "stack";
  /** Set only when the gap is opened with ?for= (learning for a role or project). */
  learnFor?: LearnForView | null;
  editable: boolean;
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
  notice: GapNotice | null;
  /** Why some gap edits are off right now (path built, or the one removal used). */
  lockNote: string | null;
  tree: SkillTree;
  order: GapOrder | null;
  groups: { id: string; title: string; meta: string; cards: GapCard[] }[];
  startHere: { skillId: string; name: string; text: string } | null;
  addable: { skillId: string; name: string }[];
};

export type ReviewStatus = "suggested" | "approved" | "rejected" | "in_gap" | "removed";

export type ReviewItem = {
  skillId: string;
  name: string;
  hours: number;
  note: string;
  source: ContentSource;
  kind: "suggestion" | "graph";
  /** Set when the skill comes from outside the goal's main stack, e.g. "Extra · other stack". */
  extra?: string | null;
  status: ReviewStatus;
  /** Only skills in the gap (approved or from the graph) are ranked. */
  priority: GapPriority | null;
};

/** Role or project goal: skills to approve, reject or remove before a path is built. */
export type ReviewGap = {
  mode: "review";
  /** Set only when the gap is opened with ?for= (learning for a role or project). */
  learnFor?: LearnForView | null;
  goalType: "role" | "project";
  quest: { chip: string; title: string; text: string };
  notice: GapNotice | null;
  /** The same tree as a stack goal: suggestions dashed until approved, rejected ones left out. */
  tree: SkillTree;
  listTitle: string;
  order: GapOrder | null;
  items: ReviewItem[];
  counts: string;
  footer: string;
  canGenerate: boolean;
  /** Graph skills the user can still add to this list. */
  addable: { skillId: string; name: string }[];
};

export type EmptyGap = { mode: "empty"; title: string; text: string };

export type GapView = StackGap | ReviewGap | EmptyGap;
