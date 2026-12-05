import { PageHeader } from "@/components/PageHeader";
import { LearningPath } from "@/features/learning-path/components/LearningPath";
import { useCurrentUser } from "@/hooks/useCurrentUser";

export function PathPage() {
  const userId = useCurrentUser();
  return (
    <>
      <PageHeader
        title="Learning path"
        description="Your steps in order. Each one explains the new skill through what you already know."
      />
      <LearningPath userId={userId} />
    </>
  );
}
