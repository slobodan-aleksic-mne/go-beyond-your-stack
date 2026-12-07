import { ArrowRight, Check, Minus, Plus } from "lucide-react";
import type { ReactNode } from "react";

import type { PathChange } from "@/types";

/** A path change in three columns: what stays done, what changed, what happens next. Used by
 * Progress after a new version and by Gap before one is approved. Everything comes from the API. */
export function PathChangeColumns({ change }: { change: PathChange }) {
  const changed = change.added.length + change.removed.length > 0;
  return (
    <div className="grid gap-3 md:grid-cols-3">
      <Column title="Stays done" note="Finished work is never lost">
        {change.kept.length ? (
          change.kept.map((n) => (
            <Chip key={n} className="border-success/40 bg-success-soft text-success">
              <Check aria-hidden className="size-3" /> {n}
            </Chip>
          ))
        ) : (
          <p className="text-xs text-muted-foreground">Nothing finished yet, so nothing is lost.</p>
        )}
      </Column>
      <Column title="What changed" note={change.hoursDelta ?? "Same total time"}>
        {change.added.map((n) => (
          <Chip key={`a-${n}`} className="border-primary/40 bg-card text-brand">
            <Plus aria-hidden className="size-3" />
            <span className="sr-only">Added: </span>
            {n}
          </Chip>
        ))}
        {change.removed.map((n) => (
          <Chip key={`r-${n}`} className="border-danger/40 bg-danger-soft text-danger line-through">
            <Minus aria-hidden className="size-3" />
            <span className="sr-only">Removed: </span>
            {n}
          </Chip>
        ))}
        {!changed && <p className="text-xs text-muted-foreground">Only the order changed.</p>}
      </Column>
      <Column title="What happens next" note={change.ahead}>
        {change.next ? (
          <p className="flex items-center gap-1.5 text-sm font-medium">
            <ArrowRight aria-hidden className="size-4 text-brand" /> {change.next}
          </p>
        ) : (
          <p className="text-sm">Every step is done.</p>
        )}
      </Column>
    </div>
  );
}

function Column({ title, note, children }: { title: string; note: string; children: ReactNode }) {
  return (
    <div className="space-y-2 rounded-lg border bg-card p-3">
      <div>
        <p className="text-xs font-semibold tracking-wide text-muted-foreground uppercase">
          {title}
        </p>
        <p className="text-[11px] text-muted-foreground">{note}</p>
      </div>
      <div className="flex flex-wrap gap-1.5">{children}</div>
    </div>
  );
}

function Chip({ className, children }: { className: string; children: ReactNode }) {
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-xs ${className}`}
    >
      {children}
    </span>
  );
}
