import { PageHeader } from "@/components/PageHeader";
import { HistoryList } from "@/features/learning-path/components/HistoryList";
import { useCurrentUser } from "@/hooks/useCurrentUser";

export function HistoryPage() {
  const userId = useCurrentUser();
  return (
    <>
      <PageHeader
        title="Path history"
        description="Every version of your path, newest first, and why it changed."
      />
      <HistoryList userId={userId} />
    </>
  );
}
