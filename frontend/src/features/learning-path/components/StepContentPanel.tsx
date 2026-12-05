import { ArrowRightLeft } from "lucide-react";

import { SourceBadge } from "@/components/SourceBadge";
import { Skeleton } from "@/components/ui/skeleton";

import { useStepContent } from "../api";

type StepContentPanelProps = { userId: string; skillId: string; id: string };

export function StepContentPanel({ userId, skillId, id }: StepContentPanelProps) {
  const { data, isPending, error } = useStepContent(userId, skillId, true);

  if (isPending) return <Skeleton id={id} className="h-40 w-full" />;
  if (error) {
    return (
      <p id={id} className="text-sm text-destructive">
        The plan for this step didn't load: {error.message}
      </p>
    );
  }

  return (
    <div id={id} className="space-y-4 text-sm">
      <div className="rounded-md border-l-4 border-primary bg-accent/50 p-3">
        <p className="flex flex-wrap items-center gap-2 font-medium">
          <ArrowRightLeft aria-hidden className="size-4 text-primary" />
          From what you know
          <SourceBadge source={data.source} />
        </p>
        <p className="mt-1">{data.transferNote}</p>
      </div>
      <div>
        <h4 className="font-medium">What you'll learn</h4>
        <ul className="mt-1 list-disc space-y-1 pl-5">
          {data.objectives.map((o) => (
            <li key={o}>{o}</li>
          ))}
        </ul>
      </div>
      <div>
        <h4 className="font-medium">Exercise</h4>
        <p className="mt-1">{data.exercise}</p>
      </div>
      <div>
        <h4 className="font-medium">Done when</h4>
        <ul className="mt-1 list-disc space-y-1 pl-5">
          {data.completionCriteria.map((c) => (
            <li key={c}>{c}</li>
          ))}
        </ul>
      </div>
    </div>
  );
}
