// Mock goal endpoints: the goal card, the dry-run preview of a switch, and the switch itself.
// Every goal family keeps its own path; switching saves the old one and brings back the new one's.
import { ApiError } from "@/api/client";
import { mockRead, mockWrite, snapshot } from "../core/mode";
import { pathsAfterSwitch, savedPathOf } from "../core/paths";
import { goalOf } from "../core/goalOf";
import { familyOf, pathKey, scenario, updateScenario, type GoalKey } from "../core/scenario";
import { stackCarryOver, stackGoalProgress } from "../core/stacks/profile";
import { activeStack } from "../core/stacks/session";
import { specOf } from "../core/stacks/edits";
import { stackKeyOf } from "../core/stacks/languageSpec";
import type { Goal, GoalCard, GoalChoice, GoalList, GoalPreview } from "@/types";

import data from "./mocks/profile.json";
import { tierDistance } from "../core/homeStack";
import { ownCarryOver } from "./carryOver";
import { graphCard, graphPreview } from "./graphGoal";
import { journeyState } from "../progress/journey";

type GoalPart = Pick<GoalCard, "typeLabel" | "title" | "distance" | "carryOver">;
const cards = data.goalCards as unknown as Partial<Record<string, GoalPart>>;
const progressParts = data.goalProgress as unknown as Record<
  string,
  Omit<GoalCard, keyof GoalPart>
>;
const previews = data.previews as Record<string, Omit<GoalPreview, "isCurrent">>;
const homeOf = () => scenario().user?.homeStack ?? "";

export const keyOf = (c: GoalChoice): GoalKey => goalOf(c).goal;
const FIRST: Omit<GoalPreview, "isCurrent"> = {
  versionText: "starts your first path",
  rows: [{ kind: "add", text: "Starts your first path. You review its skills on the Gap page." }],
};
const titleOf = (goal: string) =>
  specOf(goal)?.title ?? cards[stackKeyOf(familyOf(goal))]?.title ?? "your old";

/** GET /api/v1/users/{user_id}/goals: a finished goal says so ("Finished goal · New stack"). */
/** GET /api/v1/users/{user_id}/goals: the current goal (active, or just finished) with its card. */
export function fetchGoals(): Promise<GoalList> {
  return mockRead(() => {
    const s = scenario();
    const j = journeyState();
    if (!s.goal) return { items: [], homeStackOffer: null };
    const card = goalCard();
    const goal: Goal = {
      ...(j.active
        ? card
        : { ...card, typeLabel: card.typeLabel.replace("Your goal", "Finished goal") }),
      id: String(s.goal),
      isActive: j.active,
      pathId: s.pathGenerated ? s.variant : null,
      finished: j.finished,
    };
    return { items: [goal], homeStackOffer: j.homeStackOffer };
  });
}

function goalCard(): GoalCard {
  const s = scenario();
  const stack = activeStack();
  // A language on its own ("rust-lang") shares its stack's card; the title comes from the spec.
  const base = graphCard(s.goal) ?? snapshot(cards, stackKeyOf(s.goal));
  const card = {
    ...base,
    ...(stack
      ? stackGoalProgress(stack.spec, stack.done, stack.version)
      : snapshot(progressParts, s.pathGenerated ? pathKey() : "none")),
  };
  const spec = specOf(s.goal);
  if (spec) card.carryOver = stackCarryOver(spec);
  else card.carryOver = ownCarryOver(card.carryOver);
  // The API returns the distance from the user's home stack; the snapshots store it per home.
  // The Elixir role and project ("role", "project") are measured to Elixir.
  const target = s.goal === "role" || s.goal === "project" ? "elixir" : s.goal;
  const distance = homeOf() ? (tierDistance(homeOf(), target) ?? card.distance) : null;
  const meta = s.goalMeta;
  if (meta) {
    const kind = meta.type === "role" ? "Role" : `Project · built with ${meta.stackLabel ?? ""}`;
    return { ...card, typeLabel: `Your goal · ${kind}`, title: meta.title, distance };
  }
  if (s.goal === "project") return { ...card, title: s.projectText, distance };
  return spec ? { ...card, title: spec.title, distance } : { ...card, distance };
}

/** A preview snapshot, or the graph-built goal's own. */
const previewOf = (goal: string, at: string) =>
  graphPreview(goal) ?? snapshot(previews, `${stackKeyOf(goal)}|${at}`);

/** POST /api/v1/users/{user_id}/goal-previews: a dry run, no writes and no lock. */
export function previewGoal(choice: GoalChoice): Promise<GoalPreview> {
  return mockRead(() => {
    const s = scenario();
    const { goal, goalMeta } = goalOf(choice);
    const isCurrent =
      goal === s.goal &&
      choice.type !== "project" &&
      (goalMeta?.title ?? null) === (s.goalMeta?.title ?? null);
    // Nothing built yet and nothing saved for that goal: one honest line, no version talk.
    if (!s.pathGenerated && !savedPathOf(goal)) return { ...FIRST, isCurrent };
    const fresh = previewOf(goal, "none");
    if (familyOf(goal) === familyOf(s.goal)) {
      if (!s.pathGenerated) return { ...fresh, isCurrent };
      const active = activeStack();
      if (active) return { versionText: `version ${active.version}`, rows: [], isCurrent };
      return {
        ...previewOf(goal, s.variant === "v2" ? "2" : "3"),
        isCurrent,
      };
    }
    const back = savedPathOf(goal);
    const rows: GoalPreview["rows"] = [
      ...(s.pathGenerated
        ? [
            {
              kind: "kept" as const,
              text: "Kept on your profile: the skills you finished and the levels you set",
            },
          ]
        : []),
      ...(back
        ? [
            {
              kind: "add" as const,
              text: `Your ${titleOf(goal)} path comes back where you left it`,
            },
          ]
        : fresh.rows.filter((r) => r.kind === "add")),
      s.pathGenerated
        ? {
            kind: "history",
            text: `Your ${titleOf(s.goal)} path is saved and comes back if you switch back`,
          }
        : { kind: "history", text: "You have no path yet, so nothing is replaced" },
    ];
    return {
      versionText: back ? "picks up your saved path" : "starts a new path",
      rows,
      isCurrent,
    };
  }, 200);
}

/** POST /api/v1/users/{user_id}/goals: deactivate the old goal and insert the new one in one transaction. */
export function switchGoal(choice: GoalChoice): Promise<void> {
  return mockWrite(() => {
    if (choice.type === "project" && !choice.description.trim())
      throw new ApiError(422, "Describe the project.", {
        description: "Describe the project in a sentence.",
      });
    const { goal, goalMeta } = goalOf(choice);
    updateScenario({
      goal,
      goalMeta,
      projectText: choice.type === "project" ? choice.description.trim() : "",
      review: {},
      ...pathsAfterSwitch(goal),
    });
  });
}
