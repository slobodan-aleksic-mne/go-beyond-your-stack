import { GraduationCap } from "lucide-react";

import { cn } from "@/lib/utils";
import type { LearnedBadge } from "@/types";

type LearnedBadgeViewProps = { badge: LearnedBadge; className?: string };

/** The green badge on what a finished learning path gave the user; the hint shows on hover. */
export function LearnedBadgeView({ badge, className }: LearnedBadgeViewProps) {
  return (
    <span
      title={badge.hint}
      className={cn(
        "inline-flex items-center gap-1 rounded-full bg-success-soft px-1.5 py-px align-middle font-sans text-[10px] font-medium whitespace-nowrap text-success",
        className,
      )}
    >
      <GraduationCap aria-hidden className="size-3" />
      {badge.label}
      <span className="sr-only">: {badge.hint}</span>
    </span>
  );
}
