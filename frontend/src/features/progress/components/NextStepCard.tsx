import { Link } from "react-router";

import type { ProgressView } from "@/types";

import { ExerciseChecklist } from "./ExerciseChecklist";
import { MarkDoneButton } from "./MarkDoneButton";
import { TransferCoachCard } from "./TransferCoachCard";

type NextStepCardProps = {
  userId: string;
  next: NonNullable<ProgressView["next"]>;
  onDone: () => void;
};

/** What comes next: the current step, why it is next, its exercise, and Mark as done. */
export function NextStepCard({ userId, next, onDone }: NextStepCardProps) {
  return (
    <section
      aria-labelledby="next-title"
      className="space-y-4 rounded-xl border-2 border-primary bg-card p-5"
    >
      <div className="space-y-1">
        <div className="flex items-start justify-between gap-2">
          <p className="font-mono text-[11px] text-brand">What comes next</p>
          <span className="rounded-full bg-primary-soft px-2 py-0.5 text-[11px] font-medium text-accent-foreground">
            {next.pill}
          </span>
        </div>
        <h1 id="next-title" className="text-xl font-semibold tracking-tight">
          {next.name}
        </h1>
        <p className="text-xs text-muted-foreground">{next.meta}</p>
      </div>
      <div className="rounded-lg bg-surface-low p-3 text-xs">
        <p className="font-medium">Why this one</p>
        <p className="text-muted-foreground">{next.why}</p>
      </div>
      <TransferCoachCard userId={userId} skillId={next.skillId} />
      <ExerciseChecklist
        userId={userId}
        skillId={next.skillId}
        prompt={next.exercise.prompt}
        items={next.exercise.items}
      />
      <div className="flex flex-wrap items-center justify-between gap-3 border-t pt-4">
        <Link
          to="/path"
          state={{ openStep: next.skillId }}
          className="text-sm font-medium text-brand hover:underline"
        >
          {next.action}
        </Link>
        <MarkDoneButton userId={userId} skillId={next.skillId} name={next.name} onDone={onDone} />
      </div>
      <p className="text-xs text-muted-foreground">
        Marking a step done saves your progress only. You set your level separately after.
      </p>
    </section>
  );
}
