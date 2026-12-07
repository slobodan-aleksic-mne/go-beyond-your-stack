// Mock only, deleted with mock-api/. The demo user's choices, which every mock endpoint reads to
// pick a precomputed snapshot. It stores choices, never computed values. json-server keeps them
// in mock-api/db.json, so the journey survives reloads and restarts until the Rust API replaces it.
import type { CustomSkillDraft, UserSkill } from "@/types";

import type { StackGapEdits } from "./stackTypes";
import { readState, setCurrentUser, withoutSaving, writeState } from "./store";
import { homeStackOf } from "./homeStack";
import { withParents } from "./parents";

export type { StackGapEdits, StackVersion } from "./stackTypes";

/** A target stack id from STACK_TIERS (e.g. "elixir", "go"), or a project or role goal. */
export type GoalKey = string;

type Linked = { skillId: string; name: string };
export type StoredRole = {
  id: string;
  title: string;
  company: string;
  startYear: number;
  endYear: number | null;
  skills: Linked[];
};
export type StoredProject = {
  id: string;
  name: string;
  summary: string;
  /** Missing in sessions saved before projects belonged to roles. */
  roleId?: string | null;
  /** Missing in sessions saved before projects had dates; the read falls back to the role's. */
  startYear?: number;
  endYear?: number | null;
  skills: Linked[];
  /** Added when a role or project learning path was completed; kept through edits. */
  fromPath?: boolean;
};

/** What the user chose when a role or project runs on a stack's graph (shown instead of it). */
export type GoalMeta = { type: "role" | "project"; title: string; stackLabel?: string };

export type Scenario = {
  user: { name: string; homeStack: string } | null;
  goal: GoalKey;
  goalMeta?: GoalMeta | null;
  projectText: string;
  exunit: "suggested" | "approved" | "rejected" | "removed";
  liveview: boolean;
  removed: string | null;
  custom: {
    skillId: string;
    name: string;
    status: "suggested" | "in_gap" | "rejected";
    draftId?: string;
  }[];
  /** Review statuses per list, e.g. "project:ok" → "SAASSR". */
  review: Record<string, string>;
  /** Custom skills added on a role or project gap, with their review letter (S, A or R). */
  reviewCustom: Record<
    string,
    { skillId: string; name: string; letter: string; draftId?: string }[]
  >;
  pathGenerated: boolean;
  variant: string;
  /** Steps finished after Elixir syntax and Mix & Hex, in path order. */
  done: number;
  proposal: "pending" | "discarded" | "applied";
  checklist: Record<string, number>;
  skills: UserSkill[];
  learnedLevels: Record<string, number>;
  experience: { roles: StoredRole[]; projects: StoredProject[]; importedFrom: string | null };
  recent: { text: string; source: "ai" | "graph" | "fallback" }[];
  lastProposal: string | null;
  /** A new path version the user has not acknowledged yet (Progress and Path say so). */
  pathChangeUnseen: boolean;
  /** Who made the latest path version: the AI coach (default) or a gap edit. */
  pathChangeBy?: "coach" | "gap";
  /** Each goal's path while another goal is active, by goal family; it comes back on return. */
  savedPaths: Partial<Record<string, SavedPath>>;
  /** Gap edits per stack goal: graph skills removed, graph or custom skills added (approved). */
  stackGaps: Partial<Record<string, StackGapEdits>>;
  /** Custom skill drafts by id (POST …/gap/custom-skills/drafts), kept once added. */
  customDrafts: Partial<Record<string, CustomSkillDraft>>;
  /** Skills being learned for a role or project: linked to it when their step is done. */
  /** Stack goals whose path was finished once: "Stacks learned" keeps them while they grow. */
  finishedStacks?: string[];
  /** When each stack path was finished (ISO time), shown on "Stacks learned". */
  finishedAt?: Partial<Record<string, string>>;
  learnFor?: Partial<Record<string, { kind: "role" | "project" | "stack"; id: string }>>;
  /** The study plan: hours a day and days (0 = Sunday), and what it was set against. */
  schedule?: StudySchedule;
};

export type StudySchedule = {
  hoursPerDay: number;
  days: number[];
  /** The day the plan started ("YYYY-MM-DD") and the hours left then, to see missed days. */
  since: string;
  leftAtStart: number;
  /** Goal, path and version it was set for; another one starts the plan again. */
  basis: string;
};

export type SavedPath = Pick<Scenario, "variant" | "done" | "proposal">;

export const emptyScenario: Scenario = {
  user: null,
  goal: "elixir",
  projectText: "",
  exunit: "suggested",
  liveview: false,
  removed: null,
  custom: [],
  review: {},
  reviewCustom: {},
  pathGenerated: false,
  variant: "v2",
  done: 0,
  proposal: "pending",
  checklist: { ecto: 1 },
  skills: [],
  learnedLevels: {},
  experience: { roles: [], projects: [], importedFrom: null },
  recent: [],
  lastProposal: null,
  pathChangeUnseen: false,
  savedPaths: {},
  stackGaps: {},
  customDrafts: {},
};

/** Each goal keeps its own path; a role or project goal no longer borrows the Elixir demo path. */
export const familyOf = (goal: string) => goal;
export const familyOfVariant = (v: string) => (v.startsWith("stack-") ? v.slice(6) : "elixir");

let state: Scenario | null = null;

function load(): Scenario {
  const saved = (readState() ?? {}) as Partial<Scenario> & { parkedPath?: SavedPath };
  const { parkedPath, ...rest } = saved;
  // Sessions saved before progress was a step count start again from Ecto in progress.
  const s = { ...emptyScenario, ...rest, done: typeof saved.done === "number" ? saved.done : 0 };
  // Older sessions: one parked Elixir path, or a path left on a goal it does not belong to.
  if (parkedPath) s.savedPaths = { ...s.savedPaths, elixir: parkedPath };
  const family = familyOfVariant(s.variant);
  if (s.pathGenerated && family !== familyOf(s.goal)) {
    const { variant, done, proposal } = s;
    s.savedPaths = { ...s.savedPaths, [family]: { variant, done, proposal } };
    s.pathGenerated = false;
    s.pathChangeUnseen = false;
  }
  // The home stack is a language: an older "Python / Django" reads as "Python".
  if (s.user) s.user = { ...s.user, homeStack: homeStackOf(s.user.homeStack) };
  // A child skill is never held without its parent: older profiles get Python next to Django.
  s.skills = withParents(s.skills);
  return s;
}

/** Runs a change and undoes it: what it would do, nothing saved (gap previews). */
export function dryRun<T>(fn: () => T): T {
  const keep = scenario();
  try {
    return withoutSaving(fn);
  } finally {
    state = keep;
  }
}

/** Signs in as this user (or signs out with null); the next read loads their saved state. */
export function switchUser(id: string | null): void {
  setCurrentUser(id);
  state = null;
}

export function scenario(): Scenario {
  state ??= load();
  return state;
}

export function updateScenario(change: Partial<Scenario>): Scenario {
  state = { ...scenario(), ...change };
  writeState(state);
  return state;
}

export function replaceScenario(next: Scenario): void {
  state = next;
  writeState(state);
}

/** Key of the active path snapshot: version variant and finished steps, e.g. "v2:0". */
export function pathKey(): string {
  const s = scenario();
  return `${s.variant}:${s.done}`;
}
