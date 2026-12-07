import { ArrowRight } from "lucide-react";
import { Link } from "react-router";

import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { ResourceLinks } from "@/components/ResourceLinks";
import { SourceBadge } from "@/components/SourceBadge";
import { Button } from "@/components/ui/button";
import type { PathStep } from "@/types";

import { useStepContent } from "../api";

type StepBodyProps = { userId: string; step: PathStep };

/** An open step on the map (any step, locked ones too, to plan ahead): why it sits here, a one-line
 * transfer hint and the resources. The full coach with code and the exercise are on Progress. */
export function StepBody({ userId, step }: StepBodyProps) {
  const { data, error, isPending, refetch } = useStepContent(userId, step.skillId);
  if (isPending)
    return (
      <LoadingState
        label={`Loading ${step.name}`}
        aiNote="Loading why this step sits here. The path is already usable."
      />
    );
  if (error) return <ErrorState error={error} onRetry={() => refetch()} />;
  const current = step.status === "in_progress" || step.status === "up_next";
  return (
    <div className="space-y-5">
      <p className="text-sm">{data.why}</p>
      {/* A one-line taste of the transfer note; the full coach with code is on Progress. */}
      <p className="flex flex-wrap items-center gap-x-2 gap-y-1 rounded-lg bg-surface-low px-3 py-2 text-sm">
        <span className="font-medium">{data.transfer.title}:</span>
        <span className="text-muted-foreground">{data.transfer.hint}</span>
        <SourceBadge source={data.transfer.source} />
      </p>
      <ResourceLinks resources={data.resources} />
      {step.status !== "done" && (
        <div className="flex flex-wrap items-center justify-between gap-3 border-t pt-4">
          <p className="text-sm text-muted-foreground">
            {current
              ? "The full transfer coach with code and the exercise are on Progress."
              : step.lockNote}
          </p>
          {current && (
            <Button asChild variant="outline">
              <Link to="/progress">
                Work on it in Progress <ArrowRight aria-hidden />
              </Link>
            </Button>
          )}
        </div>
      )}
    </div>
  );
}
