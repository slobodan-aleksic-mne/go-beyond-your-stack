import type { ReactNode } from "react";

import { Button } from "@/components/ui/button";

type FallbackBannerProps = {
  message: string;
  onRetry?: () => void;
  retrying?: boolean;
  children?: ReactNode;
};

/** Amber banner shown in place when the AI failed: what happened, and Retry. */
export function FallbackBanner({ message, onRetry, retrying, children }: FallbackBannerProps) {
  return (
    <div
      role="status"
      className="flex flex-wrap items-center gap-3 rounded-lg border border-warning/50 bg-warning-soft px-4 py-3 text-sm text-warning"
    >
      <p className="min-w-0 flex-1">{message}</p>
      <div className="flex gap-2">
        {children}
        {onRetry && (
          <Button
            size="sm"
            variant="outline"
            className="border-warning/60 bg-transparent text-warning hover:bg-warning/10"
            onClick={onRetry}
            disabled={retrying}
          >
            {retrying ? "Retrying…" : "Retry"}
          </Button>
        )}
      </div>
    </div>
  );
}
