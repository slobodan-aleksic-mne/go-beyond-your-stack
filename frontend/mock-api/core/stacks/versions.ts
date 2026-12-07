// Mock only. Path versions after the first for a stack path: one per gap edit made once the path
// was built. The entry is written when the change is saved, so its "what this meant for you"
// lines describe the path at that moment, as the API's stored diff would.
import type { VersionDiff } from "@/types";

import type { StackVersion } from "../scenario";
import { stepsOf, weeksText, type StackSpec, type Step } from "./spec";

const hoursOf = (steps: Step[]) => steps.reduce((h, s) => h + s.hours, 0);

/** The version entry for a change, from the path before it and the edited spec after it. */
export function versionEntry(
  spec: StackSpec,
  done: number,
  change: "add" | "remove",
  name: string,
  before: Step[],
): StackVersion {
  const after = stepsOf(spec);
  const hours = hoursOf(after) - hoursOf(before);
  const left = hoursOf(after.slice(done));
  const kept = after.slice(0, done).map((s) => s.short);
  const next = after[done];
  return {
    change,
    names: name,
    hours,
    kept,
    lines: [
      kept.length
        ? `Your ${kept.length} finished ${kept.length === 1 ? "step stays" : "steps stay"} done`
        : "Nothing finished yet, so nothing is lost",
      `${hours >= 0 ? "+" : "−"}${Math.abs(hours)} h · ${left} h left, ${weeksText(left)}`,
      next ? `Next step: ${next.name}` : "Every step is done",
      "Your skill levels change only when you set them",
    ],
  };
}

/** Progress diffs for versions 2, 3, …; the last one happened just now. */
export function versionDiffs(versions: StackVersion[]): VersionDiff[] {
  return versions.map((v, i) => {
    const from = i + 1;
    const to = i + 2;
    const last = i === versions.length - 1;
    const verb = v.change === "add" ? "added" : "removed";
    const hours = `${v.hours >= 0 ? "+" : "−"}${Math.abs(v.hours)} h`;
    return {
      id: `v${from}-v${to}`,
      tab: `v${from} → v${to}`,
      title: `Version ${from} → ${to}`,
      meta: `${last ? "just now" : "today"} · you ${verb} ${v.names} ${v.where ?? "on the gap page"}`,
      impact: { title: "What this meant for you", lines: v.lines },
      rows: [
        {
          kind: v.change,
          names: v.names,
          reason:
            v.change === "add"
              ? "You added it to this goal; it comes after your finished steps"
              : "You removed it from this goal",
          hours,
        },
        ...(v.kept.length
          ? [
              {
                kind: "done" as const,
                names: v.kept.join(", "),
                reason: "Finished work is never discarded",
                hours: null,
              },
            ]
          : []),
      ],
    };
  });
}
