import { X } from "lucide-react";
import { toast } from "sonner";

import { SourceBadge } from "@/components/SourceBadge";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";
import type { ReviewItem } from "@/types";

import { useGapChange, type GapAction } from "../api";
import { PriorityBadge, PriorityReason } from "./PriorityBadge";

/** One skill a role or project needs: approve, reject, undo, or remove a graph skill. */
export function ReviewRow({ item }: { item: ReviewItem }) {
  const change = useGapChange();
  const run = (action: GapAction) =>
    change.mutate({ skillId: item.skillId, action }, { onError: (e) => toast.error(e.message) });
  const off = item.status === "rejected" || item.status === "removed";
  return (
    <li
      className={cn(
        "flex flex-wrap items-center gap-3 rounded-lg border bg-card px-4 py-3",
        item.status === "approved" && "border-success/60",
        off && "opacity-60",
      )}
    >
      <div className="min-w-0 flex-1 space-y-0.5">
        <p className="flex flex-wrap items-center gap-2">
          {item.priority && <PriorityBadge priority={item.priority} />}
          <span className={cn("font-mono text-xs", off && "line-through")}>{item.name}</span>
          <SourceBadge
            source={item.source}
            label={item.source === "ai" ? "Suggested by AI" : undefined}
          />
          {item.extra && (
            <span className="rounded-full border border-dashed px-2 py-0.5 text-[11px] text-muted-foreground">
              {item.extra}
            </span>
          )}
        </p>
        <p className="text-xs text-muted-foreground">{item.note}</p>
        {item.priority && <PriorityReason priority={item.priority} />}
      </div>
      <span className="font-mono text-[11px] text-muted-foreground">{item.hours} h</span>
      {item.status === "suggested" && (
        <span className="flex gap-1.5">
          <Button size="xs" variant="outline" onClick={() => run("reject")}>
            Reject
          </Button>
          <Button size="xs" onClick={() => run("approve")}>
            Approve
          </Button>
        </span>
      )}
      {item.status === "in_gap" && (
        <>
          <span className="rounded-full bg-success-soft px-2 py-0.5 text-[11px] text-success">
            In gap
          </span>
          <Button
            size="icon-xs"
            variant="ghost"
            aria-label={`Remove ${item.name}`}
            onClick={() => run("remove")}
          >
            <X aria-hidden />
          </Button>
        </>
      )}
      {item.status !== "suggested" && item.status !== "in_gap" && (
        <span className="flex items-center gap-2">
          <span
            className={cn(
              "rounded-full px-2 py-0.5 text-[11px]",
              item.status === "approved"
                ? "bg-success-soft text-success"
                : "bg-surface-low text-muted-foreground",
            )}
          >
            {{ approved: "Approved", rejected: "Rejected", removed: "Removed" }[item.status]}
          </span>
          <Button size="xs" variant="link" className="h-auto px-0" onClick={() => run("undo")}>
            Undo
          </Button>
        </span>
      )}
    </li>
  );
}
