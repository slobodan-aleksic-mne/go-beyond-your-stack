import { ArrowLeft } from "lucide-react";
import { Link } from "react-router";

import { ApiError } from "@/api/client";
import { EmptyState } from "@/components/EmptyState";
import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { Button } from "@/components/ui/button";

import { useProgress } from "../api";
import { AfterThat } from "./AfterThat";
import { DoneBanner } from "./DoneBanner";
import { HomeStackOfferCard } from "./HomeStackOfferCard";
import { LevelDialog } from "./LevelDialog";
import { NextStepCard } from "./NextStepCard";
import { PathChangedBanner } from "./PathChangedBanner";
import { PathChanges } from "./PathChanges";
import { ProgressSidebar } from "./ProgressSidebar";

type ProgressCheckProps = {
  userId: string;
  askLevel: boolean;
  onLevelClosed: () => void;
  onStepDone: () => void;
};

/** The Progress page body: done, what comes next, what happens when the path changes. */
export function ProgressCheck({ userId, askLevel, onLevelClosed, onStepDone }: ProgressCheckProps) {
  const { data, error, isPending, refetch } = useProgress(userId);
  if (isPending) return <LoadingState label="Loading your progress" />;
  if (error instanceof ApiError && error.status === 404)
    return (
      <EmptyState
        icon={false}
        title="No progress yet"
        text={error.message}
        actions={
          <Button asChild>
            <Link to="/gap">Open the gap analysis</Link>
          </Button>
        }
      />
    );
  if (error) return <ErrorState error={error} onRetry={() => refetch()} />;
  return (
    <div className="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,1fr)_19rem]">
      <div className="space-y-5">
        {data.pathChanged && <PathChangedBanner change={data.pathChanged} />}
        {data.doneBanner && <DoneBanner banner={data.doneBanner} />}
        {data.next ? (
          <NextStepCard userId={userId} next={data.next} onDone={onStepDone} />
        ) : (
          <EmptyState
            title="Every step is done"
            text="Your path is complete."
            actions={
              <>
                <Button asChild>
                  <Link to="/profile" state={{ changeGoal: "stack" }}>
                    Choose your next goal
                  </Link>
                </Button>
                <Button asChild variant="outline">
                  <Link to="/profile">
                    <ArrowLeft aria-hidden /> Back to my skills
                  </Link>
                </Button>
              </>
            }
          />
        )}
        {data.homeStackOffer && <HomeStackOfferCard offer={data.homeStackOffer} />}
        <AfterThat steps={data.after} />
        <PathChanges changes={data.changes} lastChange={data.lastChange} />
      </div>
      <ProgressSidebar view={data} userId={userId} />
      {askLevel && data.levelCheck && (
        // A dialog of its own per skill: it never starts with the level of the step before.
        <LevelDialog
          key={data.levelCheck.skillId}
          check={data.levelCheck}
          onClose={onLevelClosed}
        />
      )}
    </div>
  );
}
