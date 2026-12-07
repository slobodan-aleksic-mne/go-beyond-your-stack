// Mock step actions on the Progress check: tick exercise items, then mark the current step done.
import { ApiError } from "@/api/client";
import { mockRead, mockWrite, snapshot } from "../core/mode";
import { scenario, updateScenario } from "../core/scenario";
import type { Checklist } from "@/types";

import checklists from "./mocks/checklist.json";
import { stackSkillInfo } from "../core/stacks/content";
import { linkLearned } from "../experience/learn";
import { recordFinishedGoal } from "./finish";
import { stored } from "./read";

const byMask = checklists as Record<string, Omit<Checklist, "checked">>;
const ALL = 7;

const maskOf = (skillId: string) => scenario().checklist[skillId] ?? 0;

/** GET …/skills/{skill_id}/checklist-items: ticked items, and whether Mark as done unlocks. */
export function fetchChecklist(skillId: string): Promise<Checklist> {
  return mockRead(() => {
    const mask = maskOf(skillId);
    return {
      ...snapshot(byMask, String(mask)),
      checked: [0, 1, 2].map((i) => (mask & (1 << i)) !== 0),
    };
  }, 80);
}

/** PUT …/skills/{skill_id}/checklist-items/{item_id} { isDone }: tick or untick one item. */
export function setItem(skillId: string, index: number, isDone: boolean): Promise<void> {
  return mockWrite(() => {
    if (!Number.isInteger(index) || index < 0 || index > 2)
      throw new ApiError(404, "There is no such checklist item.");
    if (typeof isDone !== "boolean") throw new ApiError(422, "Send isDone: true or false.");
    const s = scenario();
    const mask = isDone ? maskOf(skillId) | (1 << index) : maskOf(skillId) & ~(1 << index);
    updateScenario({ checklist: { ...s.checklist, [skillId]: mask } });
  }, 80);
}

/** PATCH …/paths/{path_id} { isChangeSeen: true }: the user read what the new version means; idempotent. */
export function seePathChange(): Promise<void> {
  return mockWrite(() => {
    updateScenario({ pathChangeUnseen: false });
  }, 80);
}

/** POST …/skills/{skill_id}/completions: only the current step; changes progress, never the level. */
export function markDone(skillId: string): Promise<void> {
  return mockWrite(() => {
    if (stored().next?.skillId !== skillId)
      throw new ApiError(409, "This step is not the current one any more. Showing the latest.");
    if (maskOf(skillId) !== ALL) throw new ApiError(422, "Finish the exercise first.");
    updateScenario({ done: scenario().done + 1 });
    linkLearned(skillId, stackSkillInfo(skillId)?.name ?? skillId);
    recordFinishedGoal(new Date().toISOString());
  });
}
