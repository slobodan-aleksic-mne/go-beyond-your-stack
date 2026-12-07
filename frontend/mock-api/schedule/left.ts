// Mock only. The hours of the active path still to do, as the study plan measures them: the
// path's hours left, minus the share of the current step's exercise already ticked (3 items).
import type { PathView } from "@/types";

import { snapshot } from "../core/mode";
import { pathKey, scenario } from "../core/scenario";
import { activeStack, stackPathNow } from "../core/stacks/session";
import { stepsOf } from "../core/stacks/spec";
import paths from "../learning-path/mocks/paths.json";

const byPath = paths as unknown as Record<string, PathView>;
const ticks = (mask: number) => [0, 1, 2].filter((i) => (mask & (1 << i)) !== 0).length;

/** Null without a built path. */
export function hoursLeftNow(): number | null {
  const s = scenario();
  if (!s.pathGenerated) return null;
  const path = stackPathNow() ?? snapshot(byPath, pathKey());
  const a = activeStack();
  const current = a ? stepsOf(a.spec)[a.done] : undefined;
  const credit = current ? (current.hours * ticks(s.checklist[current.id] ?? 0)) / 3 : 0;
  return Math.max(0, path.summary.hoursLeft - credit);
}

/** What the plan was set against: a new path version or goal starts it again from today. */
export function planBasis(): string {
  const s = scenario();
  return `${s.goal}|${s.variant}|${activeStack()?.version ?? ""}`;
}
