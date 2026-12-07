import { Sparkles } from "lucide-react";

import { settingOf, useSettings } from "@/api/useSettings";
import { ErrorState } from "@/components/ErrorState";
import { FallbackBanner } from "@/components/FallbackBanner";
import { ResourceLinks } from "@/components/ResourceLinks";
import { TransferNote } from "@/components/TransferNote";
import { Skeleton } from "@/components/ui/skeleton";

import { useStepTransfer } from "../api";
import { ExplainMore } from "./ExplainMore";
import { StepLesson } from "./StepLesson";

type TransferCoachCardProps = { userId: string; skillId: string };

/** Where the step is learned (Path only orders it): the AI transfer coach the current step explained through the stack the user
 * knows, with code side by side when the API has it. The same cached note as on Path (no new AI
 * call); with the AI on, its longer lesson and the explain-more questions too. The template,
 * labelled, when the AI is off or down. */
export function TransferCoachCard({ userId, skillId }: TransferCoachCardProps) {
  const { data, error, isPending, refetch, isFetching } = useStepTransfer(userId, skillId);
  const aiOn = settingOf(useSettings(userId).data, "ai-assistance")?.value ?? true;
  return (
    <section aria-labelledby="coach-title" className="space-y-2">
      <h2 id="coach-title" className="flex items-center gap-2 text-sm font-medium">
        <Sparkles aria-hidden className="size-4 text-brand" />
        Transfer coach: from what you know
      </h2>
      {isPending ? (
        <Skeleton
          role="status"
          aria-label="Loading the transfer note"
          className="h-28 rounded-lg"
        />
      ) : error ? (
        <ErrorState error={error} onRetry={() => refetch()} />
      ) : (
        <>
          {data.notice && (
            <FallbackBanner
              message={data.notice}
              // Switched off by the user: trying again changes nothing.
              onRetry={aiOn ? () => void refetch() : undefined}
              retrying={isFetching}
            />
          )}
          <TransferNote note={data.transfer} />
          {data.explain.length > 0 && (
            <ExplainMore userId={userId} skillId={skillId} actions={data.explain} />
          )}
          {data.lesson && <StepLesson lesson={data.lesson} />}
          <ResourceLinks resources={data.resources} />
        </>
      )}
    </section>
  );
}
