// Mock only, deleted with the mocks. The stack specs (skills, prerequisites, hours, notes) that
// stand in for the skill graph, and the pure rules the API applies to them: step order, step
// states and XP. Nothing here reads the session, so scenario.ts can import it.
import { scenario } from "../scenario";
import type { CodeSample, ContentSource, Distance, PathStepStatus, Resource } from "@/types";

import elixir from "../elixir-spec.json";
import raw from "../stacks.json";
import { graphSpecOf } from "./graphSpec";
import { languageKey, languageSpec } from "./languageSpec";

export type StackSkill = {
  id: string;
  name: string;
  short: string;
  category: string;
  tier: 1 | 2;
  hours: number;
  target: number;
  base: number;
  needs: string[];
  home: string | null;
  carry: { from: string; to: string; text: string } | null;
  newConcept: string | null;
  why: string;
  transfer: string;
  template: string;
  code: { from: CodeSample; to: CodeSample } | null;
  exercise: { prompt: string; items: string[] };
  resources: Omit<Resource, "meta">[];
  /** "user" for a skill the user added on the gap page. */
  source?: ContentSource;
  /** Prerequisites that left the plan because the user has them (the tree still links them). */
  knownNeeds?: string[];
  /** Added after the path was finished: its step follows the capstone. */
  afterCapstone?: boolean;
};

/** A graph skill the user can add to this stack's gap. */
export type StackExtra = {
  id: string;
  name: string;
  hours: number;
  /** Curated only; a graph plan's extras have none (URLs are never invented). */
  resource?: Omit<Resource, "meta">;
};

export type StackSpec = {
  title: string;
  target: string;
  tier: Distance;
  headStart: number;
  badgeNew: { id: string; title: string; description: string };
  capstone: {
    id: string;
    name: string;
    why: string;
    exercise: string;
    items: string[];
    resources: Omit<Resource, "meta">[];
  };
  skills: StackSkill[];
  extras: StackExtra[];
  /** Built from the skill graph, not hand-written: its head start is the skills already held. */
  fromGraph?: boolean;
  /** Skills left out because the user already has them (shown as "Already learned"). */
  /** Skills of the plan the user already has, with what they needed among each other. */
  known?: { id: string; name: string; needs?: string[] }[];
};

const ELIXIR = elixir as unknown as StackSpec;
const BASE = raw as unknown as Record<string, StackSpec>;
/** Every stack goal, and each one's language on its own ("rust-lang", "elixir-lang"). */
export const STACKS: Partial<Record<string, StackSpec>> = { ...BASE };
for (const [key, spec] of [...Object.entries(BASE), ["elixir", ELIXIR] as const]) {
  const lang = languageSpec(spec, key);
  if (lang) STACKS[languageKey(key)] = lang;
}

/** A goal's plan: hand-written, or built from the skill graph for a "g-…" chain goal. */
export const stackSpec = (key: string): StackSpec | undefined => STACKS[key] ?? graphSpecOf(key);
export const specBase = (key: string): StackSpec | undefined =>
  key === "project" || key === "role" || (key === "elixir" && elixirOnEngine())
    ? ELIXIR
    : stackSpec(key);
// Ana's Elixir demo path once it runs on the engine (gap-analysis/elixirEngine.ts moves it).
const elixirOnEngine = () => scenario().variant === "stack-elixir";
export const elixirSpec = ELIXIR;
/** The study plan until the user sets one: 1.5 h a day, Monday to Friday. */
export const DEFAULT_PLAN = { hoursPerDay: 1.5, days: [1, 2, 3, 4, 5] };
/** Hours a week at the user's study plan (Path's week plan and every "about N weeks"). */
export const perWeek = () => {
  const st = scenario().schedule ?? DEFAULT_PLAN;
  return st.hoursPerDay * st.days.length;
};
export const XP_PER_HOUR = 10;
export const HOME_NAMES: Partial<Record<string, string>> = {
  python: "Python",
  django: "Django",
  postgresql: "PostgreSQL",
};

/** A step on the path: the skills in order, then the capstone (after every Tier 2 skill). */
export type Step = {
  id: string;
  name: string;
  short: string;
  tier: 1 | 2 | 3;
  hours: number;
  xp: number;
  needs: string[];
  skill: StackSkill | null;
};

export function stepsOf(spec: StackSpec): Step[] {
  const skills = spec.skills.map((s): Step => ({
    ...s,
    xp: s.hours * XP_PER_HOUR,
    needs: s.needs,
    skill: s,
  }));
  const core = spec.skills.filter((s) => s.tier === 2 && !s.afterCapstone).map((s) => s.id);
  const c = spec.capstone;
  const capstone: Step = {
    id: c.id,
    name: c.name,
    short: "the capstone",
    tier: 3,
    hours: 0,
    xp: 0,
    needs: core,
    skill: null,
  };
  // Skills learned after the path was finished keep the finished capstone before them.
  const late = (s: Step) => s.skill?.afterCapstone === true;
  return [...skills.filter((s) => !late(s)), capstone, ...skills.filter(late)];
}

export type StepState = { step: Step; status: PathStepStatus; lockNote: string | null };

/** Done before `done`, the current one at `done`, and the rest locked with what unlocks them. */
export function statesOf(spec: StackSpec, done: number, started: boolean): StepState[] {
  const steps = stepsOf(spec);
  const current = steps[done];
  return steps.map((step, i): StepState => {
    if (i < done) return { step, status: "done", lockNote: null };
    if (i === done) return { step, status: started ? "in_progress" : "up_next", lockNote: null };
    if (step.tier === 3)
      return { step, status: "locked", lockNote: "Unlocks after all Tier 2 steps" };
    const open = step.needs.map((n) => steps.findIndex((x) => x.id === n)).find((j) => j >= done);
    const after = open === undefined ? current : steps[open];
    return {
      step,
      status: "locked",
      lockNote: `Unlocks after ${after?.short ?? "the step before"}`,
    };
  });
}

/** "about 4 weeks" at the user's hours per week. */
export const weeksText = (hours: number) => {
  const w = Math.max(1, Math.ceil(hours / perWeek()));
  return `about ${w} ${w === 1 ? "week" : "weeks"}`;
};

export const tierLabel = (t: Distance) =>
  ({ close: "Close · quick quest", medium: "Medium · steady quest", far: "Far · hard quest" })[t];

export const stackVariant = (key: string) => `stack-${key}`;
