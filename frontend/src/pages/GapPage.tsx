import { GapView } from "@/features/gap-analysis/components/GapView";
import { JourneyGate } from "@/features/journey/components/JourneyGate";
import { usePageUser } from "@/hooks/usePageUser";

/** Gap analysis for the active goal. */
export function GapPage() {
  const { userId } = usePageUser();
  return (
    <JourneyGate userId={userId}>
      <GapView userId={userId} />
    </JourneyGate>
  );
}
