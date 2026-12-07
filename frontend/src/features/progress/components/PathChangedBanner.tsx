import { GitBranch, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import type { PathChange } from "@/types";

import { useSeePathChange } from "../api";

type PathChangedBannerProps = { change: PathChange };

/** After a new path version: one line (title, version, why) until the user dismisses it; the
 * full change stays under "When the path changes". Everything comes from the API. */
export function PathChangedBanner({ change }: PathChangedBannerProps) {
  const seen = useSeePathChange();
  return (
    <section
      role="status"
      aria-labelledby="path-changed-title"
      className="flex items-center gap-3 rounded-xl border border-primary/40 bg-primary-soft/50 px-4 py-2.5"
    >
      <span
        aria-hidden
        className="grid size-7 shrink-0 place-items-center rounded-full bg-primary text-primary-foreground"
      >
        <GitBranch className="size-3.5" />
      </span>
      <p className="min-w-0 flex-1 text-sm">
        <span id="path-changed-title" className="font-semibold">
          {change.title}
        </span>{" "}
        <span className="rounded-full bg-card px-2 py-0.5 font-mono text-[11px] font-medium text-brand">
          {change.version}
        </span>
        <span className="block truncate text-xs text-muted-foreground">Why: {change.reason}</span>
      </p>
      <Button asChild size="sm" variant="ghost" className="shrink-0 text-brand">
        <a href="#versions">See what changed</a>
      </Button>
      <Button
        size="icon-sm"
        variant="ghost"
        aria-label="Dismiss: got it"
        disabled={seen.isPending}
        onClick={() => seen.mutate()}
      >
        <X aria-hidden />
      </Button>
    </section>
  );
}
