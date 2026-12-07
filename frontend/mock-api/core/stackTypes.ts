// Mock only. The user's gap edits on a stack goal, stored in the scenario.
export type StackGapEdits = {
  removed: string[];
  added: {
    skillId: string;
    name: string;
    custom: boolean;
    draftId?: string;
    /** Added to a finished path (learned for a role or project): its step comes after the capstone. */
    afterCapstone?: boolean;
  }[];
  /** Path versions after the first: one per gap edit made once the path was built. */
  versions?: StackVersion[];
};

/** A gap edit on a built path, as Progress lists it ("Version 1 → 2"). */
export type StackVersion = {
  change: "add" | "remove";
  names: string;
  hours: number;
  /** Written when the change is saved: what it meant for the user's progress then. */
  lines: string[];
  kept: string[];
  /** Where the change was made, e.g. "for Shopwave checkout"; the gap page when missing. */
  where?: string;
};
