// Mock only, deleted with mock-api/. Which goal a choice switches to. A role (a general title done
// in a stack the user picks) and a project built with a stack other than Elixir use that stack's
// skill graph; goalMeta keeps
// what the user chose, so the goal card and the gap show the role or project, not the stack.
import { ApiError } from "@/api/client";
import type { GoalChoice } from "@/types";

import { goalStackLabel } from "./homeStack";
import { goalRoleOf } from "./roles";
import type { GoalMeta } from "./scenario";
import { stackSpec } from "./stacks/spec";

export function goalOf(c: GoalChoice): { goal: string; goalMeta: GoalMeta | null } {
  if (c.type === "stack") return { goal: c.stackId, goalMeta: null };
  if (c.type === "role") {
    const title = goalRoleOf(c.roleId);
    if (!title) throw new ApiError(422, "Pick a role from the list.", { goal: "Pick a role." });
    const label = c.stackId ? goalStackLabel(c.stackId) : "";
    if (!c.stackId || !label)
      throw new ApiError(422, "Pick the stack for this role.", { goal: "Pick a stack." });
    // The Elixir / Phoenix role keeps its own review list (the "role" goal).
    return {
      goal: c.stackId === "elixir" ? "role" : c.stackId,
      goalMeta: { type: "role", title: `${title} · ${label}`, stackLabel: label },
    };
  }
  const stack = c.stackId && c.stackId !== "elixir" ? stackSpec(c.stackId) : undefined;
  if (c.stackId && c.stackId !== "elixir" && !stack)
    throw new ApiError(422, "Pick a stack from the list.", { goal: "Pick a stack." });
  return {
    goal: stack && c.stackId ? c.stackId : "project",
    goalMeta: {
      type: "project",
      title: c.description.trim(),
      stackLabel: stack?.title ?? "Elixir / Phoenix",
    },
  };
}
