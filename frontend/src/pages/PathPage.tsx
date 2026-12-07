import { useLocation } from "react-router";

import { JourneyGate } from "@/features/journey/components/JourneyGate";
import { LearningPath } from "@/features/learning-path/components/LearningPath";
import { StudyPlanCard } from "@/features/schedule/components/StudyPlanCard";
import { usePageUser } from "@/hooks/usePageUser";

/** The learning path: the map of steps; the work itself happens on Progress. */
export function PathPage() {
  const { userId } = usePageUser();
  const focus = (useLocation().state as { openStep?: string } | null)?.openStep;
  return (
    <JourneyGate userId={userId}>
      <LearningPath
        userId={userId}
        focusStep={focus}
        studyPlan={<StudyPlanCard userId={userId} />}
      />
    </JourneyGate>
  );
}
