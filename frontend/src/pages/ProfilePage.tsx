import { useLocation } from "react-router";

import { ExperienceCard } from "@/features/experience/components/ExperienceCard";
import { GoalCard } from "@/features/profile/components/GoalCard";
import { ProfileHeader } from "@/features/profile/components/ProfileHeader";
import { SkillsPanel } from "@/features/skills/components/SkillsPanel";
import { usePageUser } from "@/hooks/usePageUser";
import type { GoalType } from "@/types";

/** Profile: who the user is and their skills (left), the goal, what carries over and past experience (right). */
export function ProfilePage() {
  const { userId } = usePageUser();
  const location = useLocation();
  const changeTo = (location.state as { changeGoal?: GoalType } | null)?.changeGoal;
  return (
    <div className="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,1fr)_21rem]">
      <div className="space-y-6">
        <ProfileHeader userId={userId} />
        <SkillsPanel userId={userId} />
      </div>
      <div className="space-y-4">
        {/* Keyed by the navigation, so "Add new stack" opens the goal picker again. */}
        <GoalCard key={location.key} userId={userId} changeTo={changeTo} />
        <ExperienceCard userId={userId} />
      </div>
    </div>
  );
}
