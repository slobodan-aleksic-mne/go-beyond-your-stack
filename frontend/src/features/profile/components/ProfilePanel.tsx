import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { Card, CardContent } from "@/components/ui/card";

import { useProfile } from "../api";
import { GoalForm } from "./GoalForm";
import { ProfileSummary } from "./ProfileSummary";

export function ProfilePanel({ userId }: { userId: string }) {
  const { data, isPending, error, refetch } = useProfile(userId);

  if (isPending) return <LoadingState label="Loading your profile" />;
  if (error) return <ErrorState title="Your profile didn't load" error={error} onRetry={refetch} />;

  return (
    <div className="space-y-6">
      <ProfileSummary profile={data} />
      <Card>
        <CardContent>
          {/* Remount when the saved goal changes, so the form shows the stored values. */}
          <GoalForm key={data.goal?.id ?? "none"} userId={userId} goal={data.goal} />
        </CardContent>
      </Card>
    </div>
  );
}
