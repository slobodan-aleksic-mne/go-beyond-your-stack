import { CalendarClock, RefreshCw } from "lucide-react";
import type { ReactNode } from "react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import type { ScheduleBehind } from "@/types";

import { useRecalculate } from "../api";

type BehindNoticeProps = { userId: string; behind: ScheduleBehind; extra?: ReactNode };

/** Missed study days: the API's text, the new finish date, and Recalculate to accept it. */
export function BehindNotice({ userId, behind, extra }: BehindNoticeProps) {
  const recalc = useRecalculate(userId);
  return (
    <div className="space-y-2.5 rounded-lg border border-warning/40 bg-warning-soft p-3">
      <p className="flex items-center gap-2 text-sm font-semibold text-warning">
        <CalendarClock aria-hidden className="size-4" />
        {behind.title}
      </p>
      <p className="text-sm">{behind.text}</p>
      <p className="flex flex-wrap items-center gap-2 font-mono text-[11px]">
        <s className="text-muted-foreground">{behind.plannedFinish}</s>
        <span aria-hidden>→</span>
        <span className="rounded-full bg-card px-2 py-0.5 font-medium">{behind.newFinish}</span>
      </p>
      {behind.keepDate && <p className="text-xs text-muted-foreground">{behind.keepDate}</p>}
      <div className="flex flex-wrap gap-2">
        <Button
          size="sm"
          disabled={recalc.isPending}
          onClick={() =>
            recalc.mutate(undefined, {
              onSuccess: (v) =>
                toast.success(`Recalculated: you now finish ${v.finish?.date ?? ""}.`),
              onError: (e) => toast.error(e.message),
            })
          }
        >
          <RefreshCw aria-hidden /> Recalculate
        </Button>
        {extra}
      </div>
    </div>
  );
}
