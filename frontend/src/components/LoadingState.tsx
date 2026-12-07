import { LoaderCircle } from "lucide-react";

import { Skeleton } from "@/components/ui/skeleton";

/** Skeletons in the page layout; an optional line says what the AI is doing meanwhile. */
export function LoadingState({ label, aiNote }: { label: string; aiNote?: string }) {
  return (
    <div role="status" aria-label={label} className="space-y-4 rounded-xl border bg-card p-5">
      <Skeleton className="h-4 w-1/4" />
      <Skeleton className="h-3 w-1/2" />
      <div className="grid grid-cols-3 gap-3">
        <Skeleton className="h-16" />
        <Skeleton className="h-16" />
        <Skeleton className="h-16" />
      </div>
      {aiNote && (
        <p className="flex items-start gap-2 text-sm text-muted-foreground">
          <LoaderCircle aria-hidden className="mt-0.5 size-4 shrink-0 animate-spin text-brand" />
          {aiNote}
        </p>
      )}
    </div>
  );
}
