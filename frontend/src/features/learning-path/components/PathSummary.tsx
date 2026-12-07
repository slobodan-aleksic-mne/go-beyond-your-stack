import { ArrowRight } from "lucide-react";
import type { ReactNode } from "react";

import { ProgressBar } from "@/components/ProgressBar";
import { SourceBadge } from "@/components/SourceBadge";
import { Button } from "@/components/ui/button";
import type { PathView } from "@/types";

/** Summary: steps done, quest XP, time left, and 'Continue' to the current step. */
export function PathSummary({
  path,
  onContinue,
}: {
  path: PathView;
  onContinue: (skillId: string) => void;
}) {
  const s = path.summary;
  const continueStep = path.continueStep;
  return (
    <section aria-labelledby="path-title" className="space-y-5 rounded-xl border bg-card p-5">
      {/* The title and Continue share one row; only a phone stacks them. */}
      <div className="flex flex-col items-stretch gap-4 sm:flex-row sm:items-center sm:justify-between">
        <div className="min-w-0 flex-1 space-y-1.5">
          <p className="font-mono text-[11px] text-brand">Your learning path</p>
          <h1 id="path-title" className="text-xl font-semibold tracking-tight text-balance">
            {path.goalTitle}
          </h1>
          <p className="flex flex-wrap items-center gap-2 font-mono text-[11px] text-muted-foreground">
            <SourceBadge
              source={path.orderSource}
              label={
                path.orderSource === "ai"
                  ? "Order by AI · checked by the graph"
                  : "Order from skill graph"
              }
            />
            <SourceBadge
              source={path.notesSource}
              label={path.notesSource === "ai" ? "Notes by AI" : "Notes: template"}
            />
            Version {path.versionNumber} · {path.updated}
          </p>
        </div>
        {continueStep && (
          <Button className="shrink-0" onClick={() => onContinue(continueStep.skillId)}>
            {continueStep.label} <ArrowRight aria-hidden />
          </Button>
        )}
      </div>
      <dl className="grid gap-4 sm:grid-cols-3">
        <Meter label="Steps" value={`${s.doneSteps} of ${s.totalSteps} done`}>
          <ProgressBar percent={s.stepsPercent} label="Steps done" tone="success" />
        </Meter>
        <Meter label="Quest XP" value={`${s.xpEarned} / ${s.xpTotal}`}>
          <ProgressBar percent={s.xpPercent} label="Quest XP earned" />
        </Meter>
        <Meter label="Time left" value={`${s.hoursLeft} h · ${s.weeksLeft}`}>
          <p className="text-xs text-muted-foreground">At {s.hoursPerWeek} hours a week</p>
        </Meter>
      </dl>
    </section>
  );
}

function Meter({ label, value, children }: { label: string; value: string; children: ReactNode }) {
  return (
    <div className="space-y-1.5">
      <div className="flex items-baseline justify-between gap-2">
        <dt className="text-xs font-medium">{label}</dt>
        <dd className="font-mono text-[11px] text-muted-foreground">{value}</dd>
      </div>
      {children}
    </div>
  );
}
