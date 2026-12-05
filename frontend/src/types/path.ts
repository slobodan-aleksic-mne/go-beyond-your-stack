import type { PathDiff } from "./path-history";
import type { SkillSource } from "./skill";

export type StepStatus = "todo" | "in_progress" | "done" | "skipped";

export type SkillRef = {
  skillId: string;
  name: string;
};

/** One step of a path. `blocked` and `waitingOn` are computed by the API. */
export type PathStep = SkillRef & {
  order: number;
  source: SkillSource;
  targetLevel: number;
  status: StepStatus;
  blocked: boolean;
  waitingOn: SkillRef[];
  estimatedHours: number;
};

/** The active path version. Steps arrive ordered; `nextSkillId` is decided by the API. */
export type PathView = {
  versionNumber: number;
  goalId: string;
  createdAt: string;
  nextSkillId: string | null;
  steps: PathStep[];
  /** What changed from the previous version, or null for version 1. */
  lastDiff: PathDiff | null;
};

export type ReplanRequest = {
  /** The version the client was looking at; a newer one on the server means 409 Conflict. */
  expectedVersion: number;
  reason: string;
};
