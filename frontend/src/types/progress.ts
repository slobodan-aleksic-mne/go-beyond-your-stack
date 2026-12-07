import type { ScheduleStatus } from "./schedule";
export type DiffRow = {
  kind: "add" | "remove" | "keep" | "done";
  names: string;
  reason: string;
  hours: string | null;
};
/** After a new path version: what stays, what changed and what comes next (Progress banner). */
export type PathChange = {
  title: string;
  reason: string;
  /** "v2 → v3" */
  version: string;
  /** Finished steps: they stay done. */
  kept: string[];
  added: string[];
  removed: string[];
  /** "+12 h" or null when the time did not change. */
  hoursDelta: string | null;
  next: string | null;
  /** "3 steps left · 21 of 46 h done" */
  ahead: string;
};

export type VersionDiff = {
  id: string;
  tab: string;
  title: string;
  meta: string;
  /** What the change means for the user's progress: "If you apply it" for a proposal. */
  impact: { title: string; lines: string[] };
  rows: DiffRow[];
};

export type Badge = {
  id: string;
  title: string;
  description: string;
  progress: string;
  earned: boolean;
  isNew: boolean;
};

export type LevelCheck = {
  skillId: string;
  name: string;
  currentLevel: number;
  targetLevel: number;
  note: string;
  options: { level: number; action: string }[];
  /** The AI level quiz: offered (with its question count) or why not (AI off, no quiz). */
  quiz: { available: boolean; text: string };
};

/** One progress report: done banner, next step, path changes, stats and badges. */
export type ProgressView = {
  doneBanner: { title: string; text: string; badge: string | null } | null;
  /** Once the path is finished and the profile has no home stack: offer the finished one. */
  homeStackOffer: HomeStackOffer | null;
  /** False once every step is done: the sidebar's "Change goal" card is gone. */
  canChangeGoal: boolean;
  /** Shown once after a new path version, until the user dismisses it. */
  pathChanged: PathChange | null;
  /** The change that made the current version, kept on "When the path changes" after the banner
   * is dismissed; null while the path is still version 1. */
  lastChange: PathChange | null;
  next: {
    skillId: string;
    name: string;
    meta: string;
    pill: string;
    why: string;
    /** The secondary link to the step's notes on Path. */
    action: string;
    /** The exercise to finish before Mark as done unlocks. */
    exercise: { prompt: string; items: string[] };
  } | null;
  after: { skillId: string; name: string; note: string; locked: boolean }[];
  changes: {
    currentVersion: number;
    diffs: VersionDiff[];
    /** The diff shown first: the change that led to the current version. */
    openDiffId: string;
  };
  stats: {
    stepsDone: number;
    stepsTotal: number;
    stepsPercent: number;
    hoursText: string;
    xpEarned: number;
    xpTotal: number;
    xpPercent: number;
  };
  levelChanges: { name: string; change: string; when: string }[];
  badges: { earned: number; total: number; items: Badge[] };
  levelCheck: LevelCheck | null;
  /** The study plan's finish date and behind notice (the plan is the study settings). */
  schedule: ScheduleStatus;
};

/** GET /api/v1/users/{user_id}/paths/{path_id}/progress-reports: the path's report. */
export type ProgressReportList = { items: ProgressView[] };

/** "Make Go / Gin my home stack": PATCH /api/v1/users/{user_id} with `homeStack`. */
export type HomeStackOffer = { stack: string; title: string; text: string; action: string };

/** GET /api/v1/users/{user_id}/paths/{path_id}/badges: one path's badges, as Progress showed them. */
export type PathBadges = { title: string; earned: number; total: number; items: Badge[] };
