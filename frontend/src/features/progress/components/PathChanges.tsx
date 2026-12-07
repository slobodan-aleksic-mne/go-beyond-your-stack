import { PathChangeColumns } from "@/components/PathChangeColumns";
import type { ProgressView } from "@/types";

import { VersionDiff } from "./VersionDiff";

type PathChangesProps = {
  changes: ProgressView["changes"];
  /** The latest change, always shown here (the strip above links to it while it is new). */
  lastChange: ProgressView["lastChange"];
};

/** What happens when the path changes: the latest change and the diffs between versions. */
export function PathChanges({ changes, lastChange }: PathChangesProps) {
  return (
    <section id="versions" aria-labelledby="changes-title" className="scroll-mt-32 space-y-2">
      <div className="flex items-baseline justify-between">
        <h2 id="changes-title" className="text-sm font-semibold">
          When the path changes
        </h2>
        <span className="font-mono text-[11px] text-muted-foreground">
          Current: version {changes.currentVersion}
        </span>
      </div>
      {lastChange && (
        <div className="space-y-2 rounded-xl border bg-card p-4">
          <p className="text-sm font-medium">
            Latest change{" "}
            <span className="font-mono text-[11px] text-brand">{lastChange.version}</span>
            <span className="block text-xs font-normal text-muted-foreground">
              {lastChange.reason}
            </span>
          </p>
          <PathChangeColumns change={lastChange} />
        </div>
      )}
      <VersionDiff
        key={changes.diffs.map((d) => d.id).join()}
        diffs={changes.diffs}
        openId={changes.openDiffId}
      />
    </section>
  );
}
