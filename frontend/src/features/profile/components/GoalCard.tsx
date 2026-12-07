import { ArrowRight, Flag, Pencil } from "lucide-react";
import { useState } from "react";
import { Link } from "react-router";

import { DistanceBadge } from "@/components/DistanceBadge";
import { ErrorState } from "@/components/ErrorState";
import { ProgressBar } from "@/components/ProgressBar";
import { ChangeGoalDialog } from "@/components/change-goal/ChangeGoalDialog";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import type { GoalType } from "@/types";

import { useGoalCard } from "../api";
import { CarryOverCard } from "./CarryOverCard";

/** The goal card (type, target, distance, path progress) and 'What carries over'. */
export function GoalCard({ userId, changeTo }: { userId: string; changeTo?: GoalType }) {
  const { data, error, isPending, refetch } = useGoalCard(userId);
  const [changing, setChanging] = useState<GoalType | null>(changeTo ?? null);
  if (isPending)
    return <Skeleton role="status" aria-label="Loading your goal" className="h-44 rounded-xl" />;
  if (error) return <ErrorState error={error} onRetry={() => refetch()} />;
  if (!data) return null;
  return (
    <div className="space-y-4">
      <section
        aria-labelledby="goal-title"
        className="overflow-hidden rounded-xl border border-primary/50 bg-card shadow-xs"
      >
        <div className="space-y-4 bg-linear-to-b from-primary-soft/60 to-card p-5">
          <div className="flex items-start gap-3">
            <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-primary text-primary-foreground">
              <Flag aria-hidden className="size-5" />
            </span>
            <div className="min-w-0 flex-1 space-y-0.5">
              <p className="text-[11px] font-medium tracking-wide text-muted-foreground uppercase">
                {data.typeLabel}
              </p>
              <h2 id="goal-title" className="text-xl leading-tight font-semibold break-words">
                {data.title}
              </h2>
            </div>
            {data.distance && <DistanceBadge distance={data.distance} />}
          </div>
          <div className="space-y-2 rounded-lg border bg-card/80 p-3">
            <p className="flex items-baseline justify-between gap-2 text-xs">
              <span className="font-medium">{data.progressLabel}</span>
              {data.progressCount && (
                <span className="font-mono text-muted-foreground">{data.progressCount}</span>
              )}
            </p>
            <ProgressBar percent={data.progressPercent} label="Path progress" tone="success" />
            <p className="text-xs text-muted-foreground">{data.nextText}</p>
          </div>
          <div className="grid gap-2">
            {data.primary && (
              <Button asChild className="w-full">
                <Link to={data.primary.to}>
                  {data.primary.label} <ArrowRight aria-hidden />
                </Link>
              </Button>
            )}
            <Button
              variant={data.primary ? "outline" : "default"}
              className="w-full"
              onClick={() => setChanging(data.primary ? "project" : "stack")}
            >
              <Pencil aria-hidden /> {data.changeLabel ?? "Change goal"}
            </Button>
          </div>
        </div>
      </section>
      {/* A finished goal has nothing left to carry over into; its gap is closed. */}
      {data.primary && <CarryOverCard carryOver={data.carryOver} />}
      {changing && (
        <ChangeGoalDialog
          userId={userId}
          initialType={changing}
          onClose={() => setChanging(null)}
        />
      )}
    </div>
  );
}
