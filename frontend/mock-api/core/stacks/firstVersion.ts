// Mock only. Version 1 of a stack path as Progress lists it: what the path was built from.
import type { VersionDiff } from "@/types";

import { perWeek, type StackSpec, type Step } from "./spec";

export function firstVersion(spec: StackSpec, steps: Step[]): VersionDiff {
  const hours = (t: number) => steps.filter((s) => s.tier === t).reduce((h, s) => h + s.hours, 0);
  const names = (t: number) =>
    steps
      .filter((s) => s.tier === t)
      .map((s) => s.short)
      .join(", ");
  const total = hours(1) + hours(2);
  return {
    id: "v0-v1",
    tab: "v1",
    title: "Version 1",
    meta: "today · built from your gap",
    impact: {
      title: "What this meant for you",
      lines: [
        `${steps.length} steps from the skill graph · ${total} h at ${perWeek()} h a week`,
        spec.headStart
          ? `A ${spec.headStart}% head start from the skills you already have`
          : "No head start: none of your skills carry over to these steps",
        "Finished steps stay done if the path changes later",
        "Your skill levels change only when you set them",
      ],
    },
    rows: [
      ...[1, 2]
        .filter((t) => names(t))
        .map((t) => ({
          kind: "add" as const,
          names: names(t),
          reason: t === 1 ? "Tier 1: the foundations" : `Tier 2: the core of ${spec.target}`,
          hours: `+${hours(t)} h`,
        })),
      {
        kind: "add",
        names: spec.capstone.name,
        reason: "Capstone: puts every skill together",
        hours: null,
      },
    ],
  };
}
