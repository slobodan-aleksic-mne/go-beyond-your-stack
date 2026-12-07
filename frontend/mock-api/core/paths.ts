// Mock only, deleted with the mocks. Which path each goal gets and what happens to paths when the
// goal changes: every goal family keeps its own path, and switching back brings it back.
import { familyOf, pathKey, scenario, type Scenario } from "./scenario";
import { STACKS, stackSpec, stackVariant } from "./stacks/spec";

/**
 * The path each goal builds. The Elixir stack goal is Ana's precomputed demo; a role or project
 * goal builds its own path from the skills approved on its gap; every stack in the specs gets
 * its own path from the skill graph.
 */
export const PATH_VARIANT: Partial<Record<string, string>> = {
  elixir: "v2",
  project: stackVariant("project"),
  role: stackVariant("role"),
  ...Object.fromEntries(Object.keys(STACKS).map((k) => [k, stackVariant(k)])),
};

/** The path a goal builds; a graph-built goal ("g-python-django") gets its own like any stack. */
export const pathVariantOf = (goal: string) =>
  PATH_VARIANT[goal] ?? (stackSpec(goal) ? stackVariant(goal) : undefined);

/** Paths whose finished skills and badges count: the active one and every saved one. */
export function earnedKeys(): string[] {
  const s = scenario();
  const saved = Object.values(s.savedPaths).flatMap((p) => (p ? [`${p.variant}:${p.done}`] : []));
  return [...(s.pathGenerated ? [pathKey()] : []), ...saved];
}

/** The path state after switching to `goal`: the old path is saved, the new goal's comes back. */
export function pathsAfterSwitch(goal: string): Partial<Scenario> {
  const s = scenario();
  const from = familyOf(s.goal);
  const to = familyOf(goal);
  if (from === to) return {};
  const { [to]: back, ...others } = s.savedPaths;
  const keep = s.pathGenerated
    ? { [from]: { variant: s.variant, done: s.done, proposal: s.proposal } }
    : {};
  return {
    savedPaths: { ...others, ...keep },
    pathChangeUnseen: false,
    ...(back ? { pathGenerated: true, ...back } : { pathGenerated: false }),
  };
}

/** The saved path a goal would come back to, if any. */
export const savedPathOf = (goal: string) => scenario().savedPaths[familyOf(goal)] ?? null;
