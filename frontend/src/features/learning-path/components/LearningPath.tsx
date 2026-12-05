import { useState } from "react";

import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { formatDate } from "@/lib/format";
import type { PathStep } from "@/types";

import { usePath } from "../api";
import { DiffBanner } from "./DiffBanner";
import { LevelDialog } from "./LevelDialog";
import { StepCard } from "./StepCard";

export function LearningPath({ userId }: { userId: string }) {
  const { data, isPending, error, refetch } = usePath(userId);
  const [finished, setFinished] = useState<PathStep | null>(null);

  if (isPending) return <LoadingState label="Loading your learning path" />;
  if (error)
    return <ErrorState title="Your learning path didn't load" error={error} onRetry={refetch} />;

  const next = data.steps.find((s) => s.skillId === data.nextSkillId);

  return (
    <div className="space-y-8">
      {data.lastDiff && <DiffBanner diff={data.lastDiff} />}
      <p className="text-sm text-muted-foreground">
        Version {data.versionNumber}, created {formatDate(data.createdAt)}.{" "}
        {next ? `Up next: ${next.name}.` : "Every step is done."}
      </p>
      <ol aria-label="Learning path steps" className="relative">
        <span aria-hidden className="absolute top-4 bottom-4 left-[1.0625rem] w-0.5 bg-border" />
        {data.steps.map((step) => (
          <StepCard
            key={`${data.versionNumber}-${step.skillId}-${step.skillId === data.nextSkillId}`}
            userId={userId}
            step={step}
            isNext={step.skillId === data.nextSkillId}
            onDone={setFinished}
          />
        ))}
      </ol>
      <LevelDialog
        key={finished?.skillId ?? "closed"}
        userId={userId}
        step={finished}
        onClose={() => setFinished(null)}
      />
    </div>
  );
}
