import { useLocation, useNavigate } from "react-router";

import { JourneyGate } from "@/features/journey/components/JourneyGate";
import { HomeStackOfferCard } from "@/features/progress/components/HomeStackOfferCard";
import { ProgressCheck } from "@/features/progress/components/ProgressCheck";
import { usePageUser } from "@/hooks/usePageUser";

/** Progress check: mark the step done, set the level, what comes next, and path changes. */
export function ProgressPage() {
  const { userId } = usePageUser();
  const location = useLocation();
  const navigate = useNavigate();
  const askLevel = (location.state as { askLevel?: boolean } | null)?.askLevel === true;
  return (
    // The level dialog after the last step stays open; then the finished goal steps aside.
    <JourneyGate
      userId={userId}
      hold={askLevel}
      renderOffer={(offer) => <HomeStackOfferCard offer={offer} />}
    >
      <ProgressCheck
        userId={userId}
        askLevel={askLevel}
        onStepDone={() =>
          void navigate(location.pathname, { replace: true, state: { askLevel: true } })
        }
        onLevelClosed={() => void navigate(location.pathname, { replace: true, state: null })}
      />
    </JourneyGate>
  );
}
