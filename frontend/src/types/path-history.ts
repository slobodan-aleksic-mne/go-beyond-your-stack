export type PathChangeKind = "added" | "removed" | "changed";

/** Diffs compare skill + target level and carry a reason per change. */
export type PathChange = {
  kind: PathChangeKind;
  skillId: string;
  name: string;
  fromTargetLevel: number | null;
  toTargetLevel: number | null;
  reason: string;
};

export type PathDiff = {
  fromVersion: number;
  toVersion: number;
  reason: string;
  changes: PathChange[];
};

/** One entry of the path history, newest first. */
export type PathVersionSummary = {
  versionNumber: number;
  createdAt: string;
  reason: string;
  stepCount: number;
  doneCount: number;
  isActive: boolean;
  diff: PathDiff | null;
};
