// Mock only. Step notes for the stack paths: the AI's transfer note, or the template when the AI
// fails (same exercise and resources either way, as the cached content works in the API).
import type { Resource, StepContent } from "@/types";

import { aiOff } from "../mode";
import { scenario } from "../scenario";
import { findStep } from "./edits";
import { languagePair } from "./langSnippets";
import { frameworkPair } from "./frameworkSnippets";
import { explainActions, lessonFor } from "./lesson";
import type { StackSkill } from "./spec";

const NOTICE =
  "AI coach unavailable. Showing the template note; the path and exercise are unchanged.";
const OFF_NOTICE = "AI assistance is off. Showing the template note; turn it on for the lesson.";

const hostOf = (url: string) => new URL(url).hostname.replace(/^www\./, "");
const kindName = { video: "Video", docs: "Docs", guide: "Guide" };

const withMeta = (r: Omit<Resource, "meta">[]): Resource[] =>
  r.map((x) => ({ ...x, meta: `${kindName[x.kind]} · ${hostOf(x.url)}` }));

/** GET …/skills/{skill_id}/contents for a stack path; null when the step is not a stack step. */
export function stackContent(skillId: string, mode: "ok" | "failing"): StepContent | null {
  const found = findStep(skillId);
  if (!found) return null;
  const { spec, step } = found;
  const failing = mode === "failing";
  const s: StackSkill | null = step.skill;
  const c = spec.capstone;
  const home = scenario().user?.homeStack ?? "";
  // A framework step with no hand-written code: the same feature in a framework the user knows.
  const pair = s && !s.code && s.tier !== 1 ? frameworkPair(skillId) : null;
  return {
    skillId,
    why: s?.why ?? c.why,
    notice: failing ? (aiOff() ? OFF_NOTICE : NOTICE) : null,
    transfer: {
      title: s?.carry
        ? `Coming from ${s.carry.from}`
        : pair
          ? `Coming from ${pair.fromName}`
          : s
            ? "New for you"
            : "Putting it together",
      source: failing ? "template" : "ai",
      text: s ? (failing ? s.template : s.transfer) : c.why,
      hint: "", // filled in by the route
      // Tier-1 steps with no code of their own: the same small task in both languages.
      code: s?.code ?? pair?.code ?? (s?.tier === 1 ? languagePair(home, scenario().goal) : null),
    },
    exercise: s ? s.exercise : { prompt: c.exercise, items: c.items },
    resources: withMeta(s?.resources ?? c.resources),
    doneHint: step.xp
      ? `Finish the exercise, then mark it done to earn +${step.xp} XP.`
      : "Finish the exercise, then mark the capstone done to complete your path.",
    lesson: failing ? null : lessonFor(skillId),
    explain: failing ? [] : explainActions(skillId),
  };
}

/** The exercise Progress shows for the current step. */
export const stackExercise = (skillId: string, mode: "ok" | "failing") =>
  stackContent(skillId, mode)?.exercise ?? null;

/** Name and starting level of a stack skill, for the level history on Progress. */
export function stackSkillInfo(
  skillId: string,
): { name: string; baseLevel: number; category: string } | null {
  const s = findStep(skillId)?.step.skill;
  return s ? { name: s.short, baseLevel: s.base, category: s.category } : null;
}
