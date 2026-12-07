import { GraduationCap } from "lucide-react";
import { Link } from "react-router";

import { Button } from "@/components/ui/button";
import type { LearnForView } from "@/types";

/** Shown while the gap is open to learn skills for a role or project (from Experience). */
export function LearnForBanner({ target }: { target: LearnForView }) {
  return (
    <div className="flex flex-wrap items-center gap-3 rounded-lg border border-success/40 bg-success-soft px-4 py-3">
      <GraduationCap aria-hidden className="size-5 shrink-0 text-success" />
      <div className="min-w-0 flex-1">
        <p className="text-sm font-medium">
          Learning for your {target.kind}: {target.name}
        </p>
        <p className="text-xs text-muted-foreground">{target.text}</p>
      </div>
      <Button asChild size="sm" variant="outline">
        <Link to="/profile">Back to profile</Link>
      </Button>
    </div>
  );
}
