import { SourceBadge } from "@/components/SourceBadge";
import type { StepContent } from "@/types";

import { CodeCompare } from "@/components/CodeCompare";

/** 'Coming from Django': the transfer note (AI or template) with code side by side. Plain text only. */
export function TransferNote({ note }: { note: StepContent["transfer"] }) {
  return (
    <div className="space-y-3 rounded-lg bg-surface-low p-4">
      <p className="flex items-center gap-2 text-sm font-medium">
        {note.title} <SourceBadge source={note.source} />
      </p>
      <p className="text-sm text-muted-foreground">{note.text}</p>
      {note.code && <CodeCompare from={note.code.from} to={note.code.to} />}
    </div>
  );
}
