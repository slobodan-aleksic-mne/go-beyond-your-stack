import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

import { useUserSkills } from "../api";
import { SkillSearch } from "./SkillSearch";
import { SkillTable } from "./SkillTable";

export function SkillsPanel({ userId }: { userId: string }) {
  const { data, isPending, error, refetch } = useUserSkills(userId);

  return (
    <Card>
      <CardHeader>
        <CardTitle>
          <h2>Your skills</h2>
        </CardTitle>
        <CardDescription>
          Levels run from 1 (beginner) to 5 (expert). Changes are saved as you make them.
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-6">
        {isPending && <LoadingState label="Loading your skills" />}
        {error && <ErrorState title="Your skills didn't load" error={error} onRetry={refetch} />}
        {data && (
          <>
            <SkillTable userId={userId} skills={data} />
            <SkillSearch userId={userId} skills={data} />
          </>
        )}
      </CardContent>
    </Card>
  );
}
