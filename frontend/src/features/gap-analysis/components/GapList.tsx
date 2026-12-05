import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { SourceBadge } from "@/components/SourceBadge";

import { useGap } from "../api";
import { AddCustomSkill } from "./AddCustomSkill";
import { GapGroupSection } from "./GapGroupSection";

const sourceNote = {
  ai: "The AI transfer coach suggested these skills from your profile and goal.",
  fallback: "The AI was unavailable, so these come from a fixed list for your target stack.",
  template: "These come from a standard list for your target stack.",
} as const;

export function GapList({ userId }: { userId: string }) {
  const { data, isPending, error, refetch } = useGap(userId);

  if (isPending) return <LoadingState label="Loading your skill gap" />;
  if (error)
    return <ErrorState title="Your skill gap didn't load" error={error} onRetry={refetch} />;

  return (
    <div className="space-y-8">
      <p className="flex flex-wrap items-center gap-2 text-sm text-muted-foreground">
        <SourceBadge source={data.source} />
        {sourceNote[data.source]} Only approved skills count toward your path.
      </p>
      {data.groups.map((group) => (
        <GapGroupSection key={group.id} userId={userId} group={group} />
      ))}
      <AddCustomSkill userId={userId} />
    </div>
  );
}
