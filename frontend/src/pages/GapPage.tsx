import { PageHeader } from "@/components/PageHeader";
import { GapList } from "@/features/gap-analysis/components/GapList";
import { useCurrentUser } from "@/hooks/useCurrentUser";

export function GapPage() {
  const userId = useCurrentUser();
  return (
    <>
      <PageHeader
        title="Skill gap"
        description="The skills between you and your goal. Approve suggestions, remove what you don't need, and add what's missing."
      />
      <GapList userId={userId} />
    </>
  );
}
