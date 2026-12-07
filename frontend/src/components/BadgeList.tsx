import { Award } from "lucide-react";

import { cn } from "@/lib/utils";
import type { Badge } from "@/types";

/** A path's badges: earned ones filled, the rest dashed, each with its progress (Progress and the
 * profile's badge dialog). */
export function BadgeList({ badges }: { badges: Badge[] }) {
  return (
    <ul className="space-y-3">
      {badges.map((b) => (
        <li key={b.id} className="flex items-start gap-3">
          <span
            aria-hidden
            className={cn(
              "flex size-8 shrink-0 items-center justify-center rounded-full",
              b.earned
                ? "border border-warning/60 bg-warning-soft text-warning"
                : "border border-dashed text-muted-foreground",
            )}
          >
            <Award className="size-4" />
          </span>
          <span className="min-w-0 flex-1 text-xs">
            <span className="flex items-center gap-1.5 font-medium">
              {b.title}
              {b.isNew && (
                <span className="rounded-full bg-warning-soft px-1.5 text-[10px] text-warning">
                  New
                </span>
              )}
            </span>
            <span className="text-muted-foreground">{b.description}</span>
          </span>
          <span className="font-mono text-[11px] text-muted-foreground">{b.progress}</span>
        </li>
      ))}
    </ul>
  );
}
