// Mock only. The user's gap edits applied to a stack spec: removed skills leave the gap (and the
// prerequisites that pointed at them), added ones join as approved, source "user", placed by the
// skill graph (placeAdded.ts).
import { scenario, type StackGapEdits } from "../scenario";
import type { CustomSkillDraft } from "@/types";
import { tierDistance } from "../homeStack";
import { forUser, withKnown, withoutOwned, withProfile } from "./forProfile";
import { graphCategory } from "../graphCategory";
import { knownBefore } from "./owned";
import { placeAdded, placeCustom } from "./placeAdded";
import { STACKS, specBase, stepsOf, type StackSkill, type StackSpec, type Step } from "./spec";

const NO_EDITS: StackGapEdits = { removed: [], added: [] };
export const editsOf = (key: string) => scenario().stackGaps[key] ?? NO_EDITS;

/** The path version for a stack: 1, plus one per gap edit after the path was built. */
export const versionOf = (key: string) => 1 + (editsOf(key).versions?.length ?? 0);

function addedSkillBase(
  spec: StackSpec,
  a: StackGapEdits["added"][number],
  after: string[],
): StackSkill {
  const core = spec.skills.find((s) => s.id === a.skillId);
  // A graph skill removed earlier and added back after the path was built: same notes, new place.
  if (core) return { ...core, needs: after, source: "user" };
  const extra = spec.extras.find((x) => x.id === a.skillId);
  const draft = a.draftId ? scenario().customDrafts[a.draftId] : undefined;
  return draft
    ? fromDraft(draft, a.skillId, after)
    : {
        id: a.skillId,
        name: a.name,
        short: a.name,
        category: a.custom ? "Custom" : graphCategory(a.skillId),
        tier: 2,
        hours: extra?.hours ?? 4,
        target: 3,
        base: 0,
        needs: after,
        home: null,
        carry: null,
        newConcept: a.custom
          ? "A custom skill: saved to your graph and placed after the language basics."
          : null,
        why: "You added it to this goal.",
        transfer: `Learn ${a.name} for ${spec.target}: start from the official docs, then use it in one endpoint of your project.`,
        template: `${a.name}: follow the official docs, then use it in one endpoint.`,
        code: null,
        exercise: {
          prompt: `Use ${a.name} in one endpoint of your ${spec.target} project.`,
          items: [`${a.name} is set up in the project`, "One endpoint uses it", "A test covers it"],
        },
        resources: extra?.resource ? [extra.resource] : [],
        source: "user",
      };
}

/** The step for an added skill; one added to a finished path goes after the capstone. */
function addedSkill(
  spec: StackSpec,
  a: StackGapEdits["added"][number],
  after: string[],
): StackSkill {
  const skill = addedSkillBase(spec, a, after);
  return a.afterCapstone ? { ...skill, afterCapstone: true } : skill;
}

/** A custom skill added with an accepted draft: its notes, hours and checklist become the step's. */
const fromDraft = (d: CustomSkillDraft, id: string, after: string[]): StackSkill => ({
  id,
  name: d.name,
  short: d.name,
  category: "Custom",
  tier: 2,
  hours: d.hours,
  target: 3,
  base: 0,
  needs: after,
  home: null,
  carry: null,
  newConcept: d.description,
  why: d.placement.reason,
  transfer: d.transferNote,
  template: d.transferNote,
  code: null,
  exercise: { prompt: `Work through ${d.name} with this checklist.`, items: d.checklist },
  resources: [],
  source: "user",
});

/** The stack as the user edited its gap; undefined for a goal that is not a stack. */
export function specOf(key: string): StackSpec | undefined {
  const base = specBase(key);
  if (!base) return undefined;
  const have = knownBefore(key);
  // A graph-built plan drops what the user has and is as far as their language is from it.
  const home = scenario().user?.homeStack ?? "";
  const spec = base.fromGraph
    ? { ...withoutOwned(base, have), tier: tierDistance(home, key) ?? base.tier }
    : forUser(base, have);
  const { removed, added } = editsOf(key);
  const back = new Set(added.map((a) => a.skillId));
  const kept = spec.skills
    .filter((s) => !removed.includes(s.id) && !back.has(s.id))
    .map((s) => ({ ...s, needs: s.needs.filter((n) => !removed.includes(n)) }));
  const basics = kept
    .filter((s) => s.tier === 1)
    .slice(0, 1)
    .map((s) => s.id);
  // Never learn twice: an added skill the user has since got (Django on the profile) is no step.
  const toLearn = added.filter((a) => !have.has(a.skillId) && !have.has(a.name.toLowerCase()));
  const inPlan = new Set([...kept.map((s) => s.id), ...toLearn.map((a) => a.skillId)]);
  const placed = toLearn.map((a) => {
    const draft = a.draftId ? scenario().customDrafts[a.draftId] : undefined;
    const prereqs = draft?.prerequisites.map((p) => p.skillId) ?? [];
    const at = a.custom
      ? placeCustom(prereqs, inPlan, have, basics)
      : placeAdded(a.skillId, inPlan, have, basics);
    return { ...addedSkill(spec, a, at.needs), tier: at.tier };
  });
  const edited = { ...spec, skills: [...kept, ...placed] };
  return base.fromGraph ? edited : withKnown(withProfile(edited, have), have);
}

/** "stack-node:2" → the stack, its edited spec and the steps done; null for Elixir paths. */
export function parsePathKey(key: string): { key: string; spec: StackSpec; done: number } | null {
  const m = /^stack-([a-z0-9-]+):(\d+)$/.exec(key);
  const spec = m?.[1] ? specOf(m[1]) : undefined;
  return m?.[1] && spec ? { key: m[1], spec, done: Number(m[2]) } : null;
}

/** A step by id, for step content and progress lookups: the active path first, then any stack. */
export function findStep(id: string): { spec: StackSpec; step: Step } | null {
  const active = /^stack-([a-z0-9-]+)$/.exec(scenario().variant)?.[1];
  for (const key of [...(active ? [active] : []), ...Object.keys(STACKS)]) {
    const spec = specOf(key);
    const step = spec && stepsOf(spec).find((s) => s.id === id);
    if (spec && step) return { spec, step };
  }
  return null;
}
