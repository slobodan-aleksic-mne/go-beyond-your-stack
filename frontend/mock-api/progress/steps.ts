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

/** GET …/progress/steps/{skill}/checklist: ticked items, and whether Mark as done unlocks. */
export function fetchChecklist(skillId: string): Promise<Checklist> {
  return mockRead(() => {
    const mask = maskOf(skillId);
    return {
      ...snapshot(byMask, String(mask)),
      checked: [0, 1, 2].map((i) => (mask & (1 << i)) !== 0),
    };
  }, 80);
}

/** PUT …/progress/steps/{skill}/checklist/{item}: tick or untick one item. */
export function toggleItem({ skillId, index }: { skillId: string; index: number }): Promise<void> {
  return mockWrite(() => {
    const s = scenario();
    updateScenario({ checklist: { ...s.checklist, [skillId]: maskOf(skillId) ^ (1 << index) } });
  }, 80);
}

/** POST …/progress/path-change/seen: the user read what the new version means; idempotent. */
export function seePathChange(): Promise<void> {
  return mockWrite(() => {
    updateScenario({ pathChangeUnseen: false });
  }, 80);
}

/** POST …/progress/steps/{skill}/done: only the current step; changes progress, never the level. */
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
