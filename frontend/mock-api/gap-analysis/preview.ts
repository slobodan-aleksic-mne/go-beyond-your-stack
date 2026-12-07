// Mock only. POST …/gap-previews: what a gap add or remove would do to a built path, before the
// user approves it (no writes, like the goal preview). Null when there is no built path yet: then
// the edit changes only the gap and needs no approval.
import type { GapSkillAdd, PathChange } from "@/types";

import { mockRead } from "../core/mode";
import { dryRun, scenario } from "../core/scenario";
import { activeStack } from "../core/stacks/session";
import { stepsOf, weeksText } from "../core/stacks/spec";
import { moveElixirToEngine } from "./elixirEngine";
import { addSkillNow, changeNow } from "./handlers";

export type GapPreviewRequest =
  ({ action: "add" } & GapSkillAdd) | { action: "add" | "remove"; skillId: string; name?: string };

const hoursOf = (steps: { hours: number }[]) => steps.reduce((h, s) => h + s.hours, 0);

export function previewGapChange(input: GapPreviewRequest): Promise<PathChange | null> {
  return mockRead(() => {
    if (!scenario().pathGenerated) return null;
    return dryRun(() => {
      moveElixirToEngine();
      const was = activeStack();
      if (!was) return null;
      const before = stepsOf(was.spec);
      // The same call the save makes, as gap-items does it: with a name, or a skill id alone.
      if (input.action === "add" && "category" in input) addSkillNow(input);
      else changeNow({ skillId: input.skillId, action: input.action });
      const now = activeStack();
      if (!now) return null;
      const after = stepsOf(now.spec);
      const ids = (steps: typeof after) => new Set(steps.map((s) => s.id));
      const [had, has] = [ids(before), ids(after)];
      const hours = hoursOf(after) - hoursOf(before);
      const left = after.length - now.done;
      const leftHours = hoursOf(after.slice(now.done));
      const verb = input.action === "add" ? "add" : "remove";
      const name = input.name ?? before.find((s) => s.id === input.skillId)?.short ?? input.skillId;
      return {
        title: `Approve path version ${now.version}?`,
        reason: `You ${verb} ${name} on the gap page; nothing changes until you approve.`,
        version: `v${was.version} → v${now.version}`,
        kept: before.slice(0, was.done).map((s) => s.short),
        added: after.filter((s) => !had.has(s.id)).map((s) => s.short),
        removed: before.filter((s) => !has.has(s.id)).map((s) => s.short),
        hoursDelta: hours ? `${hours > 0 ? "+" : "−"}${Math.abs(hours)} h` : null,
        next: after[now.done]?.name ?? null,
        ahead: `${left} ${left === 1 ? "step" : "steps"} left · ${leftHours} h, ${weeksText(leftHours)}`,
      };
    });
  }, 250);
}
