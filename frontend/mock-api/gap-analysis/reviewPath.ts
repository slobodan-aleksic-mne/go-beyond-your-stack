// Mock only. A role or project goal's path is built from what the user approved on its gap: the
// Elixir graph minus the skills left out, plus approved skills outside it (Kubernetes, custom).
import { ApiError } from "@/api/client";

import { mockWrite } from "../core/mode";
import { pathVariantOf } from "../core/paths";
import { scenario, updateScenario, type StackGapEdits } from "../core/scenario";
import { specBase } from "../core/stacks/spec";
import { reviewGap, type Kind } from "./review";

/** The approved review as gap edits on the Elixir graph, saved when the path is generated. */
export function reviewSelection(kind: Kind): StackGapEdits {
  const approved = reviewGap(kind).items.filter(
    (it) => it.status === "approved" || it.status === "in_gap",
  );
  const base = specBase(kind)?.skills.map((s) => s.id) ?? [];
  const ids = new Set(approved.map((it) => it.skillId));
  return {
    removed: base.filter((id) => !ids.has(id)),
    added: approved
      .filter((it) => !base.includes(it.skillId))
      .map((it) => ({ skillId: it.skillId, name: it.name, custom: it.source === "user" })),
  };
}

/** POST /api/v1/users/{user_id}/paths: builds the path from the approved gap (at most one LLM call). */
export function generatePath(): Promise<void> {
  return mockWrite(() => {
    const variant = pathVariantOf(scenario().goal);
    if (!variant)
      throw new ApiError(
        422,
        "The demo data has a learning path for Elixir / Phoenix goals only (stack, role or project).",
      );
    const s = scenario();
    if (s.pathGenerated) return;
    // A role or project path uses exactly what was approved on its gap.
    if (s.goal === "project" || s.goal === "role")
      updateScenario({ stackGaps: { ...s.stackGaps, [s.goal]: reviewSelection(s.goal) } });
    updateScenario({
      pathGenerated: true,
      variant,
      done: 0,
      proposal: variant === "v2" ? "pending" : "applied",
    });
  }, 700);
}
