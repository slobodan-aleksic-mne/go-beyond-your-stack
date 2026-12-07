import { Check } from "lucide-react";

import type { VersionDiff } from "@/types";

type DiffImpactProps = { impact: VersionDiff["impact"] };

/** What a path change means for the user's progress; the API writes each line. */
export function DiffImpact({ impact }: DiffImpactProps) {
  if (impact.lines.length === 0) return null;
  return (
    <div className="border-b bg-surface-low/60 px-4 py-3">
      <p className="text-xs font-medium">{impact.title}</p>
      <ul className="mt-1.5 grid gap-1 sm:grid-cols-2">
        {impact.lines.map((line) => (
          <li key={line} className="flex items-start gap-1.5 text-xs text-muted-foreground">
            <Check aria-hidden className="mt-0.5 size-3 shrink-0 text-success" />
            {line}
          </li>
        ))}
      </ul>
    </div>
  );
}
