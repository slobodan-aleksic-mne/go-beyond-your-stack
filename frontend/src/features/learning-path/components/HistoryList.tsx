import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { Badge } from "@/components/ui/badge";
import { formatDate } from "@/lib/format";

import { useHistory } from "../api";
import { DiffChangeList } from "./DiffChangeList";

export function HistoryList({ userId }: { userId: string }) {
  const { data, isPending, error, refetch } = useHistory(userId);

  if (isPending) return <LoadingState label="Loading your path history" />;
  if (error)
    return <ErrorState title="Your path history didn't load" error={error} onRetry={refetch} />;
  if (data.length === 0) {
    return (
      <p className="text-muted-foreground">
        No versions yet. Set a goal to create your first path.
      </p>
    );
  }

  return (
    <ol aria-label="Path versions" className="space-y-4">
      {data.map((version) => (
        <li key={version.versionNumber} className="rounded-lg border bg-card p-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <h2 className="text-lg font-semibold">Version {version.versionNumber}</h2>
            {version.isActive && <Badge>Active</Badge>}
          </div>
          <p className="text-sm text-muted-foreground">
            {formatDate(version.createdAt)}. {version.stepCount} steps, {version.doneCount} done.
          </p>
          <p className="mt-2">{version.reason}</p>
          {version.diff && (
            <div className="mt-3 border-t pt-3">
              <h3 className="mb-2 text-sm font-medium">
                Changes from version {version.diff.fromVersion}
              </h3>
              <DiffChangeList changes={version.diff.changes} />
            </div>
          )}
        </li>
      ))}
    </ol>
  );
}
