// Mock gap edits for the stack goals built from the skill graph: remove a skill (kept as removed,
// so it can come back), add a graph or custom skill (approved at once, source "user"). Once the
// path is built, every edit is a replan: a new path version that keeps finished steps.
import { GRAPH_NAME } from "../core/skillGraph";
import { elixirOnEngine } from "./elixirEngine";
import { ApiError } from "@/api/client";
import { scenario, updateScenario, type StackGapEdits } from "../core/scenario";
import { editsOf, specOf, versionOf } from "../core/stacks/edits";
import { activeStack } from "../core/stacks/session";
import { specBase, stackSpec, stepsOf } from "../core/stacks/spec";
import { versionEntry } from "../core/stacks/versions";

const LAST = "Keep at least one skill in your gap.";
const COMPLETE = "Your path is complete, so its gap no longer changes.";

export const isGraphStack = (goal: string) =>
  stackSpec(goal) !== undefined || (goal === "elixir" && elixirOnEngine());

/** Saves the edit; on a built path also the new version. Returns the confirmation text. */
function save(
  goal: string,
  next: StackGapEdits,
  change: "add" | "remove",
  name: string,
  extendDone = false,
): string {
  const a = activeStack();
  const built = a?.key === goal;
  const before = built ? stepsOf(a.spec) : [];
  // A finished path only grows when a skill is learned for a role or project (extendDone).
  const complete = built && a.done >= before.length;
  if (complete && !extendDone) throw new ApiError(422, COMPLETE);
  // On a finished path the new skill follows the capstone, so finished work stays finished.
  if (complete && change === "add")
    next = {
      ...next,
      added: next.added.map((x, i) =>
        i === next.added.length - 1 ? { ...x, afterCapstone: true } : x,
      ),
    };
  updateScenario({ stackGaps: { ...scenario().stackGaps, [goal]: next } });
  const verb = change === "add" ? "added to" : "removed from";
  if (!built) return `${name} ${verb} your gap`;
  const spec = specOf(goal);
  const entry = spec && versionEntry(spec, a.done, change, name, before);
  const versions = [...(next.versions ?? []), ...(entry ? [entry] : [])];
  updateScenario({
    stackGaps: { ...scenario().stackGaps, [goal]: { ...next, versions } },
    pathChangeUnseen: true,
    pathChangeBy: "gap",
  });
  return `${name} ${verb} your gap · saved as path version ${versionOf(goal)}; finished steps stay done`;
}

/** DELETE or POST …/gap-items/{item_id} on a stack goal. */
export function changeGraphStack(
  goal: string,
  skillId: string,
  action: string,
  extendDone = false,
): string {
  const raw = specBase(goal);
  const spec = specOf(goal);
  if (!raw || !spec) throw new ApiError(404, "This goal has no skill graph.");
  const e = editsOf(goal);
  const a = activeStack();
  const built = a?.key === goal;
  if (action === "remove") {
    const steps = stepsOf(spec);
    const i = steps.findIndex((s) => s.id === skillId);
    const step = steps[i];
    if (!step?.skill) throw new ApiError(404, "This skill is not in your gap.");
    if (built && i < a.done)
      throw new ApiError(409, `You finished ${step.short}: finished work stays on your path.`);
    if (steps.filter((s) => s.skill).length <= 1) throw new ApiError(422, LAST);
    const added = e.added.filter((x) => x.skillId !== skillId);
    const fromGraph = raw.skills.some((s) => s.id === skillId);
    const removed = fromGraph ? [...new Set([...e.removed, skillId])] : e.removed;
    return save(goal, { ...e, added, removed }, "remove", step.name);
  }
  if (action !== "add") throw new ApiError(422, "This change is not available for this goal.");
  const core = raw.skills.find((s) => s.id === skillId);
  if (core && e.removed.includes(skillId)) {
    // Before the path: back in its place. After: added at the end, after finished steps.
    const next = built
      ? { ...e, added: [...e.added, { skillId, name: core.name, custom: false }] }
      : { ...e, removed: e.removed.filter((r) => r !== skillId) };
    return save(goal, next, "add", core.name, extendDone);
  }
  // One of the goal's suggestions, or any other skill the search found in the graph.
  const name = raw.extras.find((x) => x.id === skillId)?.name ?? GRAPH_NAME[skillId];
  if (!name || core) throw new ApiError(404, "This skill is not in the skill graph for this goal.");
  if (e.added.some((x) => x.skillId === skillId))
    throw new ApiError(409, `${name} is already in your gap.`);
  const added = [...e.added, { skillId, name, custom: false }];
  return save(goal, { ...e, added }, "add", name, extendDone);
}

/** POST …/gap-items with a custom skill: saved to the graph and added as approved. */
/** The id a custom skill gets on a stack path. */
export const stackCustomId = (name: string) =>
  `custom-${name
    .trim()
    .replace(/\s+/g, " ")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")}`;

export function addGraphStackCustom(
  goal: string,
  name: string,
  draftId?: string,
  extendDone = false,
): string {
  const clean = name.trim().replace(/\s+/g, " ");
  if (!clean || clean.length > 80) throw new ApiError(422, "Name the skill in 1 to 80 characters.");
  const spec = specOf(goal);
  const e = editsOf(goal);
  const known = spec ? stepsOf(spec) : [];
  if (known.some((k) => k.name.toLowerCase() === clean.toLowerCase()))
    throw new ApiError(409, `${clean} is already in your gap.`);
  const skillId = stackCustomId(clean);
  const added = [...e.added, { skillId, name: clean, custom: true, draftId }];
  return save(goal, { ...e, added }, "add", `${clean} (custom skill)`, extendDone);
}
