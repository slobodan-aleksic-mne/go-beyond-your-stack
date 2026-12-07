// Mock only. Goal card and preview parts for a goal with no demo snapshot: a plan built from the
// skill graph ("g-python-django"). The API words them from the plan, as it does for every stack.
import type { GoalCard, GoalPreview } from "@/types";

import { specOf } from "../core/stacks/edits";

type GoalPart = Pick<GoalCard, "typeLabel" | "title" | "distance" | "carryOver">;
type Preview = Omit<GoalPreview, "isCurrent">;

/** The card's fixed part for a graph-built goal; undefined for any other goal. */
export function graphCard(goal: string): GoalPart | undefined {
  const spec = specOf(goal);
  if (!spec?.fromGraph) return undefined;
  return {
    typeLabel: "Your goal · New stack",
    title: spec.title,
    distance: spec.tier,
    carryOver: { headStart: `${spec.headStart}% head start`, items: [], text: null },
  };
}

/** What switching to a graph-built goal adds, for the dry-run preview. */
export function graphPreview(goal: string): Preview | undefined {
  const spec = specOf(goal);
  if (!spec?.fromGraph) return undefined;
  return {
    versionText: "starts a new path",
    rows: [
      {
        kind: "add",
        text: `Starts a ${spec.title} path from the skill graph: ${spec.skills.length} skills and a capstone.`,
      },
    ],
  };
}
