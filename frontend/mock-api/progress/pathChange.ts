// Mock only. The Progress banner after a new path version, from the diff that made it: the
// finished steps that stay done, what was added or removed, and what comes next.
import type { PathChange, ProgressView, VersionDiff } from "@/types";

const namesOf = (diff: VersionDiff, kind: string) =>
  diff.rows.filter((r) => r.kind === kind).flatMap((r) => r.names.split(", "));

/** The banner for the latest diff; hours add up over its added and removed rows. */
export function pathChangeOf(
  diff: VersionDiff,
  next: string | null,
  stats: ProgressView["stats"],
): PathChange {
  const hours = diff.rows
    .filter((r) => (r.kind === "add" || r.kind === "remove") && r.hours)
    .reduce((h, r) => h + Number((r.hours ?? "0").replace("−", "-").replace(/[^\d-]/g, "")), 0);
  const left = stats.stepsTotal - stats.stepsDone;
  return {
    title: "Your learning path changed",
    reason: diff.meta,
    version: diff.tab,
    kept: namesOf(diff, "done"),
    added: namesOf(diff, "add"),
    removed: namesOf(diff, "remove"),
    hoursDelta: hours ? `${hours > 0 ? "+" : "−"}${Math.abs(hours)} h` : null,
    next,
    ahead: `${left} ${left === 1 ? "step" : "steps"} left · ${stats.hoursText} done`,
  };
}
