import { Check } from "lucide-react";

import { cn } from "@/lib/utils";

export type StepTone = "done" | "next" | "waiting" | "todo";

/** The stop on the route line. Its look follows the tone the card derived from API fields. */
export function StepMarker({ tone, order }: { tone: StepTone; order: number }) {
  return (
    <span
      aria-hidden
      className={cn(
        "relative z-10 flex size-9 items-center justify-center rounded-full border-2 text-sm font-semibold",
        tone === "done" && "border-done bg-done text-white",
        tone === "next" &&
          "border-primary bg-primary text-primary-foreground ring-4 ring-primary/20",
        tone === "waiting" && "border-dashed border-waiting bg-background text-waiting",
        tone === "todo" && "border-input bg-background text-muted-foreground",
      )}
    >
      {tone === "done" ? <Check className="size-4" /> : order}
    </span>
  );
}
