import { GitCompareArrows } from "lucide-react";

import type { PathDiff } from "@/types";

import { DiffChangeList } from "./DiffChangeList";

export function DiffBanner({ diff }: { diff: PathDiff }) {
  return (
    <aside
      aria-labelledby="diff-title"
      className="rounded-lg border border-primary/30 bg-accent/60 p-4"
    >
      <h2 id="diff-title" className="flex items-center gap-2 font-semibold">
        <GitCompareArrows aria-hidden className="size-5 text-primary" />
        Your path changed from version {diff.fromVersion} to {diff.toVersion}
      </h2>
      <p className="mt-1 text-sm">{diff.reason} Completed steps were kept.</p>
      <div className="mt-3">
        <DiffChangeList changes={diff.changes} />
      </div>
    </aside>
  );
}
