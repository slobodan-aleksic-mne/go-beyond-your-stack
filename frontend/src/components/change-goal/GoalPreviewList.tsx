import { Check, History, Minus, Plus } from "lucide-react";

import { cn } from "@/lib/utils";
import type { GoalPreview } from "@/types";

const look = {
  kept: { Icon: Check, className: "bg-surface-low text-muted-foreground" },
  add: { Icon: Plus, className: "bg-success-soft text-success" },
  remove: { Icon: Minus, className: "bg-danger-soft text-danger" },
  history: { Icon: History, className: "bg-surface-low text-muted-foreground" },
};

/** 'What happens': the API's dry run of the next path version. */
export function GoalPreviewList({ preview }: { preview: GoalPreview }) {
  return (
    <div className="overflow-hidden rounded-lg border">
      <div className="flex items-center justify-between border-b px-3 py-2">
        <span className="text-sm font-medium">What happens</span>
        <span className="font-mono text-[11px] text-muted-foreground">{preview.versionText}</span>
      </div>
      <ul className="divide-y">
        {preview.rows.map((r) => {
          const { Icon, className } = look[r.kind];
          return (
            <li key={r.text} className="flex items-start gap-2.5 px-3 py-2 text-xs">
              <span
                aria-hidden
                className={cn(
                  "mt-px flex size-4 shrink-0 items-center justify-center rounded-sm",
                  className,
                )}
              >
                <Icon className="size-3" />
              </span>
              {r.text}
            </li>
          );
        })}
      </ul>
    </div>
  );
}
