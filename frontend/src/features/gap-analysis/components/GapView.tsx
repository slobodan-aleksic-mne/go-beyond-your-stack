import { Link } from "react-router";

import { EmptyState } from "@/components/EmptyState";
import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { Button } from "@/components/ui/button";

import { useGap } from "../api";
import { GapApprovalProvider } from "./GapApproval";
import { StackGapView } from "./StackGapView";

/** The Gap page body: the goal's gap, or 'choose a goal first'. */
export function GapView({ userId }: { userId: string }) {
  const { data, error, isPending, refetch } = useGap(userId);
  if (isPending) return <LoadingState label="Loading your gap" />;
  if (error) return <ErrorState error={error} onRetry={() => refetch()} />;
  // Gap edits on a built path are previewed and approved before they save a new version.
  if (data.mode === "stack")
    return (
      <GapApprovalProvider>
        <StackGapView gap={data} />
      </GapApprovalProvider>
    );
  return (
    <div className="mx-auto max-w-xl">
      <EmptyState
        title={data.title}
        text={data.text}
        actions={
          <>
            <Button asChild>
              <Link to="/profile" state={{ changeGoal: "stack" }}>
                Change goal
              </Link>
            </Button>
            <Button asChild variant="outline">
              <Link to="/profile" state={{ changeGoal: "project" }}>
                Add skill to gap
              </Link>
            </Button>
          </>
        }
      />
    </div>
  );
}
