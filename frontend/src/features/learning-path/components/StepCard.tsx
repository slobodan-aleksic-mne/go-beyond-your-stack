import { ChevronDown, Clock, Target } from "lucide-react";
import { useState } from "react";
import { toast } from "sonner";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { formatHours, formatLevel } from "@/lib/format";
import { cn } from "@/lib/utils";
import type { PathStep, StepStatus } from "@/types";

import { useMarkStepDone } from "../api";
import { StepContentPanel } from "./StepContentPanel";
import { StepMarker, type StepTone } from "./StepMarker";

const statusLabel: Record<StepStatus, string> = {
  todo: "To do",
  in_progress: "In progress",
  done: "Done",
  skipped: "Skipped",
};

type StepCardProps = {
  userId: string;
  step: PathStep;
  isNext: boolean;
  onDone: (step: PathStep) => void;
};

export function StepCard({ userId, step, isNext, onDone }: StepCardProps) {
  const [open, setOpen] = useState(isNext);
  const markDone = useMarkStepDone(userId);
  const tone: StepTone =
    step.status === "done" ? "done" : isNext ? "next" : step.blocked ? "waiting" : "todo";
  const panelId = `step-plan-${step.skillId}`;

  return (
    <li className="relative grid grid-cols-[2.25rem_1fr] gap-4 pb-6 last:pb-0">
      <StepMarker tone={tone} order={step.order} />
      <article
        aria-label={`Step ${step.order}: ${step.name}`}
        className={cn(
          "min-w-0 rounded-lg border bg-card p-4",
          isNext && "border-primary shadow-sm",
          tone === "done" && "bg-done-soft/60",
          tone === "waiting" && "opacity-75",
        )}
      >
        <div className="flex flex-wrap items-start justify-between gap-2">
          <h3 className="text-lg font-semibold">{step.name}</h3>
          {isNext ? (
            <Badge>Up next</Badge>
          ) : (
            <Badge variant={tone === "done" ? "secondary" : "outline"}>
              {statusLabel[step.status]}
            </Badge>
          )}
        </div>
        <p className="mt-1 flex flex-wrap gap-x-4 gap-y-1 text-sm text-muted-foreground">
          <span className="inline-flex items-center gap-1">
            <Target aria-hidden className="size-4" /> Target level {formatLevel(step.targetLevel)}
          </span>
          <span className="inline-flex items-center gap-1">
            <Clock aria-hidden className="size-4" /> {formatHours(step.estimatedHours)}
          </span>
        </p>
        {step.blocked && (
          <p className="mt-2 rounded-md bg-waiting-soft px-2 py-1 text-sm text-waiting">
            Waiting on {step.waitingOn.map((w) => w.name).join(" and ")}
          </p>
        )}
        <div className="mt-3 flex flex-wrap gap-2">
          {isNext && (
            <Button
              size="sm"
              disabled={markDone.isPending}
              onClick={() =>
                markDone.mutate(step.skillId, {
                  onSuccess: () => {
                    toast.success(`${step.name} marked as done`);
                    onDone(step);
                  },
                  onError: (error) =>
                    toast.error(`${step.name} not marked as done: ${error.message}`),
                })
              }
            >
              {markDone.isPending ? "Saving…" : `Mark ${step.name} as done`}
            </Button>
          )}
          <Button
            size="sm"
            variant="ghost"
            aria-label={`${open ? "Hide" : "Show"} plan for ${step.name}`}
            aria-expanded={open}
            aria-controls={panelId}
            onClick={() => setOpen(!open)}
          >
            <ChevronDown aria-hidden className={cn("transition-transform", open && "rotate-180")} />
            {open ? "Hide plan" : "Show plan"}
          </Button>
        </div>
        {open && (
          <div className="mt-4 border-t pt-4">
            <StepContentPanel userId={userId} skillId={step.skillId} id={panelId} />
          </div>
        )}
      </article>
    </li>
  );
}
