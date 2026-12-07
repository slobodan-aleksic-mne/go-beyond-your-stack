import { useState, type ReactNode } from "react";
import { Link } from "react-router";

import { EmptyState } from "@/components/EmptyState";
import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { Button } from "@/components/ui/button";
import { ApiError } from "@/api/client";

import { usePath } from "../api";
import { PathChangeNote } from "./PathChangeNote";
import { PathSummary } from "./PathSummary";
import { PathTimeline } from "./PathTimeline";
import { StepCard } from "./StepCard";
import { WeekPlanCard } from "./WeekPlanCard";

/** The Path page body: summary and steps by tier (the current step opens in place), with the
 * study plan and the next two weeks in a sidebar. */
type LearningPathProps = {
  userId: string;
  focusStep?: string;
  /** The page's study plan card, shown at the top of the sidebar. */
  studyPlan?: ReactNode;
};

export function LearningPath({ userId, focusStep, studyPlan }: LearningPathProps) {
  const { data, error, isPending, refetch } = usePath(userId);
  const [openId, setOpenId] = useState<string | null | undefined>(focusStep);
  if (isPending) return <LoadingState label="Loading your learning path" />;
  if (error instanceof ApiError && error.status === 404)
    return (
      <EmptyState
        icon={false}
        title="No learning path yet"
        text={error.message}
        actions={
          <Button asChild>
            <Link to="/gap">Open the gap analysis</Link>
          </Button>
        }
      />
    );
  if (error) return <ErrorState error={error} onRetry={() => refetch()} />;
  const open = openId === undefined ? (data.continueStep?.skillId ?? null) : openId;
  const jump = (skillId: string) => {
    setOpenId(skillId);
    requestAnimationFrame(() =>
      document.getElementById(`step-${skillId}`)?.scrollIntoView({ behavior: "smooth" }),
    );
  };
  return (
    <div className="space-y-5">
      {data.changeNote && <PathChangeNote text={data.changeNote} />}
      <div className="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,1fr)_19rem]">
        <div className="min-w-0 space-y-6">
          <PathSummary path={data} onContinue={jump} />
          {data.timeline.length > 0 && <PathTimeline items={data.timeline} onOpen={jump} />}
          {data.tiers.map((t) => (
            <section key={t.id} aria-labelledby={`tier-${t.id}`} className="space-y-2.5">
              <div className="flex items-baseline justify-between">
                <h2 id={`tier-${t.id}`} className="text-sm font-semibold">
                  {t.title}
                </h2>
                <span className="font-mono text-[11px] text-muted-foreground">{t.meta}</span>
              </div>
              <ul className="space-y-2.5">
                {t.steps.map((s) => (
                  <StepCard
                    key={s.skillId}
                    userId={userId}
                    step={s}
                    open={open === s.skillId}
                    onToggle={() => setOpenId(open === s.skillId ? null : s.skillId)}
                  />
                ))}
              </ul>
            </section>
          ))}
        </div>
        <aside aria-label="Your plan" className="space-y-4 lg:sticky lg:top-36">
          {studyPlan}
          {data.weekPlan && <WeekPlanCard plan={data.weekPlan} onOpen={jump} />}
        </aside>
      </div>
    </div>
  );
}
