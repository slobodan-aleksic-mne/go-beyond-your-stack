// Mock only. Learning a skill for a role or project goes through the gap's own "Add skill to gap"
// (GET …/gap-items?for=project:<id>, POST …/gap-items with learnFor): the skill joins the path, and is
// linked to that role or project when its step is done.
import { ApiError } from "@/api/client";
import type { LearnForView, LearningSkill, LearnTarget } from "@/types";

import { scenario, updateScenario } from "../core/scenario";
import { activeStack } from "../core/stacks/session";
import { stepsOf } from "../core/stacks/spec";
import { stackName } from "./stacks";

type Kind = LearnTarget["kind"];

function nameOf(kind: Kind, id: string): string {
  if (kind === "stack") {
    const stack = stackName(id);
    if (!stack) throw new ApiError(404, "This stack is not one you finished.");
    return stack;
  }
  const e = scenario().experience;
  const role = kind === "role" ? e.roles.find((r) => r.id === id) : undefined;
  const project = kind === "project" ? e.projects.find((p) => p.id === id) : undefined;
  const name = role?.title ?? project?.name;
  if (!name) throw new ApiError(404, `This ${kind} no longer exists.`);
  return name;
}

/** "project:<id>" or "role:<id>" from GET …/gap-items?for=; null when absent. */
export function targetOf(raw: string | undefined): LearnTarget | null {
  if (!raw) return null;
  const [kind, ...rest] = raw.split(":");
  const id = rest.join(":");
  if ((kind !== "role" && kind !== "project" && kind !== "stack") || !id)
    throw new ApiError(422, "Learn for a role, a project or a stack you finished.");
  nameOf(kind, id);
  return { kind, id };
}

/** The gap page's banner while adding skills for a role or project. */
export function learnForView(t: LearnTarget): LearnForView {
  const name = nameOf(t.kind, t.id);
  return {
    ...t,
    name,
    text: `Each skill you add here joins your path and is linked to ${name} when you finish its step.`,
  };
}

/** After a gap add for a role or project: remember the link, and name it in the new version. */
export function recordLearnFor(t: LearnTarget, skillId: string, pathKey: string | null): void {
  const s = scenario();
  const name = nameOf(t.kind, t.id);
  const edits = pathKey ? s.stackGaps[pathKey] : undefined;
  const versions = edits?.versions?.map((v, i, all) =>
    i === all.length - 1 ? { ...v, where: `to learn for ${name}` } : v,
  );
  updateScenario({
    learnFor: { ...s.learnFor, [skillId]: t },
    ...(pathKey && edits && versions
      ? { stackGaps: { ...s.stackGaps, [pathKey]: { ...edits, versions } } }
      : {}),
  });
}

/** Skills on the path for this item, not finished yet. */
export function learningOf(kind: Kind, id: string): LearningSkill[] {
  const a = activeStack();
  const steps = a ? stepsOf(a.spec) : [];
  return Object.entries(scenario().learnFor ?? {}).flatMap(([skillId, t]) => {
    if (t?.kind !== kind || t.id !== id) return [];
    const name = steps.find((x) => x.id === skillId)?.short ?? skillId;
    return [{ skillId, name, hint: "On your learning path; linked here when you finish its step" }];
  });
}

/** Called when a step is done: a skill learned for a role or project is linked to it. */
export function linkLearned(skillId: string, name: string): void {
  const s = scenario();
  const target = s.learnFor?.[skillId];
  if (!target) return;
  // A stack's skills come from its path, so finishing the step is the link.
  if (target.kind === "stack") {
    const { [skillId]: _, ...others } = s.learnFor ?? {};
    updateScenario({ learnFor: others });
    return;
  }
  const { [skillId]: _, ...rest } = s.learnFor ?? {};
  const link = <T extends { id: string; skills: { skillId: string; name: string }[] }>(x: T): T =>
    x.id === target.id && !x.skills.some((k) => k.skillId === skillId)
      ? { ...x, skills: [...x.skills, { skillId, name }] }
      : x;
  const e = s.experience;
  updateScenario({
    learnFor: rest,
    experience:
      target.kind === "role"
        ? { ...e, roles: e.roles.map(link) }
        : { ...e, projects: e.projects.map(link) },
  });
}
