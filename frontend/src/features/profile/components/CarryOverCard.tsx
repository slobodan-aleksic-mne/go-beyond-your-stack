import { ArrowRight, ArrowRightLeft, Sprout } from "lucide-react";
import { Link } from "react-router";

import type { CarryOver } from "@/types";

/** 'What carries over': the API's "from → to" pairs and head start, or its sentence. */
export function CarryOverCard({ carryOver }: { carryOver: CarryOver }) {
  const empty = carryOver.items.length === 0;
  return (
    <section aria-labelledby="carry-title" className="space-y-3 rounded-xl border bg-card p-5">
      <div className="flex items-center justify-between gap-2">
        <h2 id="carry-title" className="flex items-center gap-2 text-sm font-semibold">
          <ArrowRightLeft aria-hidden className="size-4 text-accent-foreground" />
          What carries over
        </h2>
        {carryOver.headStart && (
          <span className="rounded-full bg-success-soft px-2 py-0.5 font-mono text-[11px] text-success">
            {carryOver.headStart}
          </span>
        )}
      </div>
      {!empty && (
        <ul aria-label="Skills that carry over" className="space-y-1.5">
          {carryOver.items.map((c) => (
            <li
              key={c.from}
              className="flex items-center gap-2 rounded-md bg-surface-low px-2.5 py-1.5 font-mono text-xs"
            >
              <span>{c.from}</span>
              <ArrowRight aria-hidden className="size-3 text-muted-foreground" />
              <span className="sr-only">carries over to</span>
              <span className="text-brand">{c.to}</span>
            </li>
          ))}
        </ul>
      )}
      {carryOver.text && (
        <div
          className={
            empty
              ? "flex gap-3 rounded-lg border border-dashed bg-surface-low/60 p-3"
              : "text-sm text-muted-foreground"
          }
        >
          {empty && <Sprout aria-hidden className="mt-0.5 size-4 shrink-0 text-success" />}
          <p className="text-sm text-muted-foreground">{carryOver.text}</p>
        </div>
      )}
      <Link
        to="/gap"
        className="inline-flex items-center gap-1 text-sm font-medium text-brand hover:underline"
      >
        Open the gap analysis <ArrowRight aria-hidden className="size-3.5" />
      </Link>
    </section>
  );
}
