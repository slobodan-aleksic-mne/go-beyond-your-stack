import { Check, ChevronDown, CircleDashed, Lock, Play } from "lucide-react";

import { SourceBadge } from "@/components/SourceBadge";
import { cn } from "@/lib/utils";
import type { PathStep, PathStepStatus } from "@/types";

import { StepBody } from "./StepBody";

const marker: Record<PathStepStatus, { Icon: typeof Check; className: string }> = {
  done: { Icon: Check, className: "bg-success text-white" },
  in_progress: { Icon: Play, className: "bg-primary text-primary-foreground" },
  up_next: { Icon: CircleDashed, className: "border-2 border-primary text-brand" },
  locked: { Icon: Lock, className: "border border-dashed text-muted-foreground" },
};

type StepCardProps = {
  userId: string;
  step: PathStep;
  open: boolean;
  onToggle: () => void;
};

/** A step that opens in place. Closed, a locked step says what unlocks it and the others why
 * they sit here; open, the body says why. */
export function StepCard({ userId, step, open, onToggle }: StepCardProps) {
  const { Icon, className } = marker[step.status];
  const current = step.status === "in_progress" || step.status === "up_next";
  return (
    <li
      id={`step-${step.skillId}`}
      className={cn(
        "scroll-mt-32 rounded-xl border bg-card",
        open && current && "border-primary ring-1 ring-primary/40",
      )}
    >
      <button
        type="button"
        aria-expanded={open}
        onClick={onToggle}
        className="flex w-full items-center gap-3 rounded-xl px-4 py-3.5 text-left focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
      >
        <span
          aria-hidden
          className={cn("flex size-8 shrink-0 items-center justify-center rounded-full", className)}
        >
          <Icon className="size-4" />
        </span>
        <span className="min-w-0 flex-1 space-y-0.5">
          <span className="flex flex-wrap items-center gap-2">
            <span className="font-mono text-xs font-medium">{step.name}</span>
            {step.source === "ai" && <SourceBadge source="ai" label="Suggested by AI" />}
          </span>
          <span className="block text-xs text-muted-foreground">{step.statusLine}</span>
          {step.reason && !open && !step.lockNote && (
            <span className="block text-xs text-muted-foreground">
              <span className="font-medium text-foreground">Why here: </span>
              {step.reason}
            </span>
          )}
          {step.lockNote && !open && (
            <span className="block text-xs text-muted-foreground">{step.lockNote}</span>
          )}
        </span>
        <ChevronDown
          aria-hidden
          className={cn("size-4 text-muted-foreground transition-transform", open && "rotate-180")}
        />
      </button>
      {open && (
        <div className="px-4 pb-5 sm:pl-15">
          <StepBody userId={userId} step={step} />
        </div>
      )}
    </li>
  );
}
