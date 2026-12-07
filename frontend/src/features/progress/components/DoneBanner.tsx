import { Award, Check } from "lucide-react";

import type { ProgressView } from "@/types";

/** Green confirmation after a step: XP, what's unlocked, and any badge earned. */
export function DoneBanner({ banner }: { banner: NonNullable<ProgressView["doneBanner"]> }) {
  return (
    <section
      role="status"
      className="flex flex-wrap items-center gap-4 rounded-xl border border-success/50 bg-success-soft p-4"
    >
      <span
        aria-hidden
        className="flex size-9 shrink-0 items-center justify-center rounded-full bg-success text-white"
      >
        <Check className="size-4" />
      </span>
      <div className="min-w-0 flex-1">
        <p className="text-sm font-semibold">{banner.title}</p>
        <p className="text-xs text-muted-foreground">{banner.text}</p>
      </div>
      {banner.badge && (
        <span className="inline-flex items-center gap-1 rounded-full border border-warning/60 bg-warning-soft px-2.5 py-1 text-xs font-medium text-warning">
          <Award aria-hidden className="size-3.5" /> {banner.badge}
        </span>
      )}
    </section>
  );
}
