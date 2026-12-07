// Mock only, deleted with mock-api/. The gap endpoints: what the API computes for each goal type.
import { ApiError } from "@/api/client";
import type { GapSkillAdd, GapView } from "@/types";

import { mockRead, mockWrite, snapshot } from "../core/mode";
import { scenario } from "../core/scenario";
import { activeStack, addableOf, stackGapNow } from "../core/stacks/session";
import { learnForView, recordLearnFor, targetOf } from "../experience/learn";
import { acceptCustom } from "./customAccept";
import { reviewGap } from "./review";
import { addReviewCustom, approveAll, changeReview } from "./reviewWrite";
import { addCustom, changeStack, stackGap } from "./stack";
import { addGraphStackCustom, changeGraphStack, isGraphStack, stackCustomId } from "./stackEdits";
import { elixirOnEngine, moveElixirToEngine } from "./elixirEngine";
import otherGoals from "./mocks/other-goals.json";
import { addParentFirst } from "../core/parents";

const others = otherGoals as unknown as Partial<Record<string, GapView>>;

export type GapAction = "approve" | "reject" | "undo" | "remove" | "add";
const ONLY_ELIXIR = "The demo data covers changes for the Elixir / Phoenix goal only.";

/** GET /api/users/{id}/gap: tree, cards and quest for a stack goal; a review list for a role or project. */
export function fetchGap(forRaw?: string): Promise<GapView> {
  return mockRead(() => {
    const view = gapNow();
    const target = targetOf(forRaw);
    if (!target || view.mode === "empty") return view;
    const learnFor = learnForView(target);
    if (view.mode === "review") return { ...view, learnFor };
    // Learning for a role or project may extend a finished path, so the gap opens for adding.
    const a = activeStack();
    const addable = view.addable.length ? view.addable : a ? addableOf(a.key) : [];
    return {
      ...view,
      learnFor,
      editable: true,
      addable,
      lockNote: view.editable ? view.lockNote : null,
    };
  }, 300);
}

function gapNow(): GapView {
  const goal = scenario().goal;
  if (goal === "elixir" && !elixirOnEngine()) return stackGap();
  if (goal === "project" || goal === "role") return reviewGap(goal);
  return withGoalLabel(stackGapNow(goal) ?? snapshot(others, goal));
}

/** A role or project built on a graph stack names itself above the "home → stack" title. */
function withGoalLabel(view: GapView): GapView {
  const meta = scenario().goalMeta;
  if (view.mode !== "stack" || !meta) return view;
  const kind = meta.type === "role" ? "Role" : "Project";
  return { ...view, quest: { ...view.quest, goalLabel: `${kind} · ${meta.title}` } };
}

/** One gap action; a change that saves a new path version answers with its confirmation. */
export function changeNow({
  skillId,
  action,
}: {
  skillId: string;
  action: GapAction;
}): { message: string } | undefined {
  {
    // Ana's scripted Elixir path moves onto the stack engine at its first gap edit.
    moveElixirToEngine();
    const goal = scenario().goal;
    if (!isGraphStack(goal) && !["elixir", "project", "role"].includes(goal))
      throw new ApiError(422, ONLY_ELIXIR);
    const message =
      goal === "elixir" && !elixirOnEngine()
        ? changeStack(skillId, action)
        : goal === "project" || goal === "role"
          ? changeReview(goal, skillId, action)
          : isGraphStack(goal)
            ? changeGraphStack(goal, skillId, action)
            : undefined;
    return message ? { message } : undefined;
  }
}

export const change = (input: { skillId: string; action: GapAction }) =>
  mockWrite(() => changeNow(input));

export function approveAllSuggestions(): Promise<void> {
  return mockWrite(() => {
    const goal = scenario().goal;
    if (goal === "project" || goal === "role") approveAll(goal);
  });
}

/** POST …/gap/items with a graph skill or a custom one; returns the API's confirmation text. */
export function addSkillNow(skill: GapSkillAdd): { message: string } {
  {
    moveElixirToEngine();
    const goal = scenario().goal;
    const custom = skill.custom === true;
    const target = skill.learnFor ? targetOf(`${skill.learnFor.kind}:${skill.learnFor.id}`) : null;
    // A custom skill's description and checklist are validated and stored first (422).
    const draftId = custom ? acceptCustom(skill) : undefined;
    const built = activeStack()?.key === goal;
    let message: string | undefined;
    let skillId = custom ? stackCustomId(skill.name) : skill.skillId;
    const review = (goal === "project" || goal === "role") && !built;
    const graph = !review && (isGraphStack(goal) || goal === "project" || goal === "role");
    // A parent is learned before its children: a missing parent (Python for Django) goes in first.
    const before =
      custom || !(review || graph)
        ? ""
        : addParentFirst(skill.skillId, (id) =>
            review ? changeReview(goal, id, "add") : changeGraphStack(goal, id, "add", !!target),
          );
    if (review) {
      if (custom) addReviewCustom(goal, skill.name, draftId);
      else changeReview(goal, skill.skillId, "add");
      skillId = custom ? `custom-${skill.name.trim().toLowerCase().replace(/\W+/g, "-")}` : skillId;
    } else if (graph) {
      // A built role or project path changes like a stack path: a new version.
      message = custom
        ? addGraphStackCustom(goal, skill.name, draftId, target !== null)
        : changeGraphStack(goal, skill.skillId, "add", target !== null);
    } else if (goal !== "elixir") throw new ApiError(422, ONLY_ELIXIR);
    else if (custom) addCustom(skill.name, draftId);
    else message = changeStack(skill.skillId, "add");
    if (target) {
      recordLearnFor(target, skillId, built ? goal : null);
      message = `${message ?? `${skill.name} added to your gap`} · linked to ${learnForView(target).name} when you finish it`;
    }
    const text = custom
      ? `${skill.name} saved as a custom skill; approve it below`
      : `${skill.name} added to your gap`;
    return { message: (message || text) + before };
  }
}

export const addSkill = (skill: GapSkillAdd) => mockWrite(() => addSkillNow(skill));
