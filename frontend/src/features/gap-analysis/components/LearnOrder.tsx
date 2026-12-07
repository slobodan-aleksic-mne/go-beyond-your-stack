import { ListOrdered } from "lucide-react";

import { SourceBadge } from "@/components/SourceBadge";
import type { GapOrder, StackGap } from "@/types";

type LearnOrderProps = { order: GapOrder; startHere?: StackGap["startHere"] };

/** One card: 'Learn in this order' (the API's order line, its source, how it was checked) and,
 * beside it, the API's 'Start here' pick. */
export function LearnOrder({ order, startHere }: LearnOrderProps) {
  return (
    <section
      aria-labelledby="learn-order"
      className="grid gap-4 rounded-xl border border-primary/40 bg-primary-soft/40 px-4 py-3 sm:grid-cols-[1fr_15rem]"
    >
      <div className="min-w-0 space-y-1.5">
        <div className="flex flex-wrap items-center gap-2">
          <ListOrdered aria-hidden className="size-4 text-brand" />
          <h2 id="learn-order" className="text-sm font-semibold">
            Learn in this order
          </h2>
          <SourceBadge
            source={order.source}
            label={order.source === "fallback" ? "From skill graph · AI unavailable" : undefined}
          />
        </div>
        <p className="font-mono text-xs break-words">{order.text}</p>
        <p className="text-[11px] text-muted-foreground">{order.note}</p>
      </div>
      {startHere && (
        <div className="space-y-0.5 border-primary/30 max-sm:border-t max-sm:pt-3 sm:border-l sm:pl-4">
          <p className="font-mono text-[11px] text-brand">Start here</p>
          <p className="text-sm font-semibold">{startHere.name}</p>
          <p className="text-xs text-muted-foreground">{startHere.text}</p>
        </div>
      )}
    </section>
  );
}
