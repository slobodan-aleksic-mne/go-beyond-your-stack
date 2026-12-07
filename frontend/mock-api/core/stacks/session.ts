// Mock only. The stack engine applied to the demo user's session: which stack path is active,
// how far it is, and the views the feature mocks return for it.
import { timelineOf } from "./timeline";
import type { PathView, StackGap } from "@/types";

import { scenario } from "../scenario";
import { stackGap } from "./gap";
import { stackPath } from "./path";
import { stackProgress, type StackProgress } from "./progress";
import { editsOf, parsePathKey, specOf, versionOf } from "./edits";
import { knownBefore } from "./owned";
import { specBase, statesOf, stepsOf, type StackSpec } from "./spec";

type Active = {
  key: string;
  spec: StackSpec;
  done: number;
  started: boolean;
  version: number;
};

/** The active stack path, or null for no path or an Elixir demo path. */
export function activeStack(): Active | null {
  const s = scenario();
  if (!s.pathGenerated) return null;
  const p = parsePathKey(`${s.variant}:${s.done}`);
  if (!p) return null;
  const current = stepsOf(p.spec)[p.done];
  const started = current ? (s.checklist[current.id] ?? 0) > 0 : false;
  return { ...p, started, version: versionOf(p.key) };
}

/** The stack's extras not yet added, then the graph skills the user removed. */
export function addableOf(goal: string) {
  const { removed, added } = editsOf(goal);
  const raw = specBase(goal);
  // Suggestions never offer what the user has (FastAPI on the profile) or what was added.
  const have = knownBefore(goal);
  const taken = new Set([...added.map((a) => a.skillId), ...have]);
  const extras = (raw?.extras ?? []).filter((x) => !taken.has(x.id));
  const back = (raw?.skills ?? []).filter((s) => removed.includes(s.id) && !taken.has(s.id));
  const fresh = (x: { name: string }) => !have.has(x.name.toLowerCase());
  return [...extras, ...back].filter(fresh).map((x) => ({ skillId: x.id, name: x.name }));
}

/** "Home → target", where a role or project goal shows the role or project, not its stack. */
function titleOf(spec: StackSpec): string {
  const s = scenario();
  const home = s.user?.homeStack?.trim() || "Your stack";
  const meta = s.goalMeta;
  if (meta?.type === "project") {
    const t = meta.title.replace(/\s+/g, " ");
    return `Project: ${t.length > 70 ? `${t.slice(0, 69)}…` : t}`;
  }
  return `${home} → ${meta?.title ?? spec.title}`;
}

/** GET …/gap for a stack goal; null when the goal is not a stack in the specs. */
export function stackGapNow(goal: string): StackGap | null {
  const spec = specOf(goal);
  if (!spec) return null;
  const a = activeStack();
  const built = a?.key === goal;
  return stackGap({
    spec,
    built,
    done: built ? a.done : 0,
    started: built ? a.started : false,
    title: titleOf(spec),
    levels: new Map(scenario().skills.map((x) => [x.skillId, x.level])),
    addable: addableOf(goal),
    version: built ? a.version : 1,
  });
}

export function stackPathNow(): PathView | null {
  const a = activeStack();
  if (!a) return null;
  const path = stackPath(a.spec, a.done, a.started, titleOf(a.spec), a.version);
  // The timeline reads the gap's tree, so it shows the same links as the skill tree.
  const tree = stackGapNow(a.key)?.tree;
  const states = statesOf(a.spec, a.done, a.started);
  return { ...path, timeline: tree ? timelineOf(a.spec, states, tree) : [] };
}

export function stackProgressNow(): StackProgress | null {
  const a = activeStack();
  return a && stackProgress(a.spec, a.done, a.started, editsOf(a.key).versions ?? []);
}
