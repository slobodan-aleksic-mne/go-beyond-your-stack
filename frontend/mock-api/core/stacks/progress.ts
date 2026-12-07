// Mock only. GET …/paths/{path_id}/progress-reports for a stack path, before the user's own level changes
// are added (features/progress/api/read.ts adds those the same way for every path).
import type { ProgressView } from "@/types";

import { stackBadges } from "./badges";
import type { StackVersion } from "../scenario";
import { firstVersion } from "./firstVersion";
import { versionDiffs } from "./versions";

import { statesOf, type StackSpec } from "./spec";

type Next = Omit<NonNullable<ProgressView["next"]>, "exercise">;
export type StackProgress = Omit<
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
  next: Next | null;
  lastDone: {
    skillId: string;
    name: string;
    askLevel: boolean;
    xp: number;
    baseLevel: number;
    targetLevel: number;
    stepsText: string;
    badge: string | null;
  } | null;
};

export function stackProgress(
  spec: StackSpec,
  done: number,
  started: boolean,
  versions: StackVersion[],
): StackProgress {
  const states = statesOf(spec, done, started);
  const steps = states.map((s) => s.step);
  const cur = states[done];
  const pct = (a: number, b: number) => (b ? Math.round((a / b) * 100) : 0);
  const total = steps.reduce((h, s) => h + s.hours, 0);
  const xpTotal = steps.reduce((x, s) => x + s.xp, 0);
  const doneHours = steps.slice(0, done).reduce((h, s) => h + s.hours, 0);
  const xpEarned = steps.slice(0, done).reduce((x, s) => x + s.xp, 0);
  const badges = stackBadges(spec, steps, done);
  const last = steps[done - 1];
  const newBadge = badges.find((b) => b.isNew);
  const needNames = cur?.step.needs.map((n) => steps.find((s) => s.id === n)?.short).join(", ");
  const tierName = (t: number) => (t === 1 ? "Tier 1 · Foundations" : "Tier 2 · Core");
  const s = cur?.step.skill;
  return {
    next: cur
      ? {
          skillId: cur.step.id,
          name: cur.step.name,
          meta: s
            ? `${tierName(s.tier)} · ${s.hours} h · +${cur.step.xp} XP · Lv ${s.base} → ${s.target}`
            : "Capstone · build it end to end",
          pill: cur.status === "in_progress" ? "In progress" : "Ready now",
          why: `${needNames ? `Its prerequisites (${needNames}) are done. ` : ""}${s?.why ?? spec.capstone.why}`,
          action: "See where it sits on your path",
        }
      : null,
    after: states.slice(done + 1, done + 5).map((x) => ({
      skillId: x.step.id,
      name: x.step.name,
      note:
        x.step.tier === 3
          ? `Capstone · ${x.lockNote?.toLowerCase()}`
          : `${x.lockNote} · ${x.step.hours} h`,
      locked: true,
    })),
    changes: {
      currentVersion: versions.length + 1,
      diffs: [firstVersion(spec, steps), ...versionDiffs(versions)],
      openDiffId: versions.length ? `v${versions.length}-v${versions.length + 1}` : "v0-v1",
    },
    stats: {
      stepsDone: done,
      stepsTotal: steps.length,
      stepsPercent: pct(done, steps.length),
      hoursText: `${doneHours} of ${total} h`,
      xpEarned,
      xpTotal,
      xpPercent: pct(xpEarned, xpTotal),
    },
    badges: { earned: badges.filter((b) => b.earned).length, total: badges.length, items: badges },
    lastDone: last
      ? {
          skillId: last.id,
          name: last.short === "the capstone" ? last.name : last.short,
          askLevel: last.skill !== null,
          xp: last.xp,
          baseLevel: last.skill?.base ?? 0,
          targetLevel: last.skill?.target ?? 0,
          stepsText:
            done === steps.length
              ? `That makes ${done} of ${steps.length} steps: your path is complete.`
              : `That makes ${done} of ${steps.length} steps; your next step is unlocked.`,
          badge: newBadge ? `Badge earned: ${newBadge.title}` : null,
        }
      : null,
  };
}
