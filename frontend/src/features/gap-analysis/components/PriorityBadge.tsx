import { cn } from "@/lib/utils";
import type { GapPriority } from "@/types";

/** The API's rank for a gap skill: number and label ('Start here', 'Next', 'Later'). */
export function PriorityBadge({ priority }: { priority: GapPriority }) {
  const first = priority.rank === 1;
  return (
    <span
      className={cn(
        "inline-flex shrink-0 items-center gap-1.5 rounded-full border px-1.5 py-0.5 text-[11px] font-medium",
        first ? "border-primary bg-primary text-primary-foreground" : "text-muted-foreground",
      )}
    >
      <span
        aria-hidden
        className={cn(
          "flex size-4 items-center justify-center rounded-full font-mono text-[10px]",
          first ? "bg-primary-foreground/20" : "bg-surface-low",
        )}
      >
        {priority.rank}
      </span>
      <span>
        <span className="sr-only">Learn order {priority.rank}: </span>
        {priority.label}
      </span>
    </span>
  );
}

/** The reason under a ranked skill: why it sits at this place in the order. */
export function PriorityReason({ priority }: { priority: GapPriority }) {
  return (
    <p className="text-xs text-muted-foreground">
      <span className="font-medium text-foreground">Why here: </span>
      {priority.reason}
    </p>
  );
}
