import { Check, Equal, Minus, Plus } from "lucide-react";
import { useState } from "react";

import { cn } from "@/lib/utils";
import type { VersionDiff as Diff } from "@/types";

import { DiffImpact } from "./DiffImpact";

const look = {
  add: { Icon: Plus, className: "bg-success-soft text-success" },
  remove: { Icon: Minus, className: "bg-danger-soft text-danger" },
  keep: { Icon: Equal, className: "bg-surface-low text-muted-foreground" },
  done: { Icon: Check, className: "bg-surface-low text-muted-foreground" },
};

/** Version-to-version diffs with a reason per change; tabs switch between versions. */
export function VersionDiff({ diffs, openId }: { diffs: Diff[]; openId: string }) {
  const [id, setId] = useState(openId);
  const diff = diffs.find((d) => d.id === id) ?? diffs[0];
  if (!diff) return null;
  return (
    <div className="overflow-hidden rounded-xl border bg-card">
      <div className="flex flex-wrap items-center justify-between gap-2 border-b px-4 py-2.5">
        <p className="text-sm">
          {diff.title}{" "}
          <span className="font-mono text-[11px] text-muted-foreground">{diff.meta}</span>
        </p>
        <div
          role="tablist"
          aria-label="Path versions"
          className="flex rounded-md bg-surface-low p-0.5"
        >
          {diffs.map((d) => (
            <button
              key={d.id}
              type="button"
              role="tab"
              aria-selected={d.id === diff.id}
              onClick={() => setId(d.id)}
              className={cn(
                "rounded-sm px-2 py-0.5 font-mono text-[11px]",
                d.id === diff.id ? "bg-card shadow-xs" : "text-muted-foreground",
              )}
            >
              {d.tab}
            </button>
          ))}
        </div>
      </div>
      <div role="tabpanel">
        <DiffImpact impact={diff.impact} />
        <ul className="divide-y">
          {diff.rows.map((r) => {
            const { Icon, className } = look[r.kind];
            return (
              <li key={r.kind + r.names} className="flex items-start gap-3 px-4 py-2.5">
                <span
                  aria-hidden
                  className={cn(
                    "mt-0.5 flex size-5 shrink-0 items-center justify-center rounded-sm",
                    className,
                  )}
                >
                  <Icon className="size-3" />
                </span>
                <span className="min-w-0 flex-1">
                  <span className="block font-mono text-xs">{r.names}</span>
                  <span className="block text-xs text-muted-foreground">{r.reason}</span>
                </span>
                {r.hours && (
                  <span className="font-mono text-[11px] text-muted-foreground">{r.hours}</span>
                )}
              </li>
            );
          })}
        </ul>
      </div>
    </div>
  );
}
