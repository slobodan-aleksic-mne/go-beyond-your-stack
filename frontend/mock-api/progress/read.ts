// Mock read of the Progress check: the stored snapshot for the journey's state, plus what the
// user changed (levels) and the next step's exercise.
import { pathChangeOf } from "./pathChange";
import { ApiError } from "@/api/client";
import { llmMode, mockRead, snapshot } from "../core/mode";
import { pathKey, scenario } from "../core/scenario";
import type { ProgressView } from "@/types";

import { stackExercise, stackSkillInfo } from "../core/stacks/content";
import { quizOffer } from "../core/stacks/quiz";
import { stackProgressNow } from "../core/stacks/session";
import { homeStackOffer } from "./homeOffer";
import { scheduleStatus } from "../schedule/routes";

import exercises from "./mocks/exercises.json";
import progress from "./mocks/progress.json";

type LastDone = {
  skillId: string;
  name: string;
  /** False for the capstone: it is a project, not a skill with a level. */
  askLevel: boolean;
  xp: number;
  baseLevel: number;
  targetLevel: number;
  stepsText: string;
  badge: string | null;
};
type Stored = Omit<
  ProgressView,
  | "doneBanner"
  | "levelCheck"
  | "levelChanges"
  | "next"
  | "pathChanged"
  | "lastChange"
  | "homeStackOffer"
  | "canChangeGoal"
  | "schedule"
> & {
  next: Omit<NonNullable<ProgressView["next"]>, "exercise"> | null;
  lastDone: LastDone | null;
};
const byKey = progress.snapshots as unknown as Record<string, Stored>;
const skills = progress.skills as Partial<Record<string, { name: string; baseLevel: number }>>;
const byExercise = exercises as Record<string, { prompt: string; items: string[] }>;
const NO_PATH = "No learning path yet. Review your gap, then generate the path.";
// Levels Ana set before the demo starts (the progress table's history).
const EARLIER = [
  { name: "Mix & Hex", change: "Lv 0 → 2", when: "yesterday" },
  { name: "Elixir syntax", change: "Lv 0 → 3", when: "2 days ago" },
];

/** The stored snapshot for the current path state (404 before there is a path). */
export function stored(): Stored {
  const s = scenario();
  if (!s.pathGenerated) throw new ApiError(404, NO_PATH);
  const stack = stackProgressNow();
  if (stack) return stack;
  const proposal =
    s.variant === "v2" ? (s.proposal === "applied" ? "pending" : s.proposal) : "applied";
  return snapshot(byKey, `${pathKey()}|${proposal}`);
}

/** GET …/paths/{path_id}/progress-reports (its one item): next step with its exercise, what changed, stats and badges. */
export function fetchProgress(): Promise<ProgressView> {
  return mockRead(() => {
    const s = scenario();
    const { lastDone: d, next, ...stock } = stored();
    // The Elixir snapshots word version 3 as a coach proposal; a gap edit made it here.
    const byGap = (meta: string) =>
      s.pathChangeBy === "gap"
        ? meta.replace("you applied an AI coach proposal", "you changed your gap")
        : meta;
    const view = {
      ...stock,
      changes: {
        ...stock.changes,
        diffs: stock.changes.diffs.map((x) => ({ ...x, meta: byGap(x.meta) })),
      },
    };
    const set = Object.entries(s.learnedLevels).flatMap(([skillId, level]) => {
      const sk = skills[skillId] ?? stackSkillInfo(skillId);
      return sk
        ? [{ name: sk.name, change: `Lv ${sk.baseLevel} → ${level}`, when: "just now" }]
        : [];
    });
    const lv = d ? (s.learnedLevels[d.skillId] ?? d.baseLevel) : 0;
    const latest = view.changes.diffs.find((x) => x.id === view.changes.openDiffId);
    // Version 1 ("built from your gap") is not a change; every later version is.
    const lastChange =
      latest && !latest.id.startsWith("v0-")
        ? pathChangeOf(latest, next?.name ?? null, view.stats)
        : null;
    return {
      ...view,
      schedule: scheduleStatus(),
      homeStackOffer: next ? null : homeStackOffer(),
      // A finished path has no goal left to change: "Choose your next goal" takes over.
      canChangeGoal: next !== null,
      next: next && {
        ...next,
        action: "See where it sits on your path",
        exercise:
          stackExercise(next.skillId, llmMode()) ??
          snapshot(byExercise, `${next.skillId}:${llmMode()}`),
      },
      pathChanged: s.pathChangeUnseen && lastChange ? lastChange : null,
      lastChange,
      doneBanner: d && {
        title: d.xp ? `${d.name} is done · +${d.xp} XP` : `${d.name} is done`,
        text: d.askLevel
          ? `${
              s.learnedLevels[d.skillId] === undefined
                ? `Your level stays ${d.baseLevel} until you change it.`
                : `Level set to ${lv}.`
            } ${d.stepsText}`
          : d.stepsText,
        badge: d.badge,
      },
      // Ana's earlier levels belong to her demo path only, never to a stack path.
      levelChanges: stackProgressNow() ? set : [...set, ...EARLIER],
      levelCheck: d?.askLevel
        ? {
            skillId: d.skillId,
            name: d.name,
            currentLevel: lv,
            targetLevel: d.targetLevel,
            note: `Was ${lv} · step target ${d.targetLevel}`,
            options: [1, 2, 3, 4, 5].map((l) => ({
              level: l,
              action: l <= lv ? `Keep level ${lv}` : `Set ${d.name} to level ${l}`,
            })),
            quiz: quizOffer(d.skillId),
          }
        : null,
    };
  });
}
