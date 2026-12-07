import { Lock, Play } from "lucide-react";

import { cn } from "@/lib/utils";

import type { ProgressView } from "@/types";

/** The steps after the next one, each saying what unlocks it. */
export function AfterThat({ steps }: { steps: ProgressView["after"] }) {
  if (steps.length === 0) return null;
  return (
    <section aria-labelledby="after-title" className="space-y-2">
      <h2 id="after-title" className="text-sm font-semibold">
        After that
      </h2>
      <ul className="divide-y rounded-xl border bg-card">
        {steps.map((s) => (
          <li key={s.skillId} className="flex items-center gap-3 px-4 py-2.5">
            <span
              aria-hidden
              className={cn(
                "flex size-7 shrink-0 items-center justify-center rounded-full border",
                s.locked ? "border-dashed text-muted-foreground" : "border-primary text-brand",
              )}
            >
              {s.locked ? <Lock className="size-3.5" /> : <Play className="size-3.5" />}
            </span>
            <span className="min-w-0">
              <span className="block font-mono text-xs">{s.name}</span>
              <span className="block text-xs text-muted-foreground">{s.note}</span>
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}
