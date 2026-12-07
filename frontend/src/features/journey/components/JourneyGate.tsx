import { CheckCircle2, Flag } from "lucide-react";
import type { ReactNode } from "react";
import { useNavigate } from "react-router";

import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { Button } from "@/components/ui/button";
import type { HomeStackOffer } from "@/types";

import { useJourney } from "../api";

type JourneyGateProps = {
  userId: string;
  children: ReactNode;
  /** Keep showing the page while it finishes something (the level dialog after the last step). */
  hold?: boolean;
  /** Shown under the card when the API offers the finished stack as home stack (Progress only). */
  renderOffer?: (offer: HomeStackOffer) => ReactNode;
};

/** Gap, Path and Progress need an active goal; without one this says what was finished and where
 * it was saved, with one action: choose the next goal. */
export function JourneyGate({ userId, children, hold, renderOffer }: JourneyGateProps) {
  const { data, error, isPending, refetch } = useJourney(userId);
  const navigate = useNavigate();
  if (hold) return children;
  if (isPending) return <LoadingState label="Loading your goal" />;
  if (error) return <ErrorState error={error} onRetry={() => refetch()} />;
  if (data.active) return children;
  const done = data.finished;
  return (
    <div className="mx-auto max-w-xl space-y-4">
      <section className="space-y-4 rounded-xl border bg-card p-6">
        <span className="grid size-11 place-items-center rounded-full bg-success-soft text-success">
          {done ? <CheckCircle2 aria-hidden /> : <Flag aria-hidden />}
        </span>
        <div className="space-y-1">
          <h1 className="text-lg font-semibold">{done ? done.title : "No active goal"}</h1>
          {done && <p className="text-sm text-muted-foreground">{done.text}</p>}
          <p className="text-sm text-muted-foreground">
            {done ? done.savedIn : "Choose a goal to see your gap, path and progress."}
          </p>
        </div>
        <Button onClick={() => void navigate("/profile", { state: { changeGoal: "stack" } })}>
          Choose your next goal
        </Button>
      </section>
      {data.homeStackOffer && renderOffer?.(data.homeStackOffer)}
    </div>
  );
}
