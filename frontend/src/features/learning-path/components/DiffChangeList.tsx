import { Minus, Pencil, Plus } from "lucide-react";

import type { PathChange, PathChangeKind } from "@/types";

const kindMeta: Record<PathChangeKind, { label: string; Icon: typeof Plus }> = {
  added: { label: "Added", Icon: Plus },
  removed: { label: "Removed", Icon: Minus },
  changed: { label: "Changed", Icon: Pencil },
};

function levelText(change: PathChange): string {
  if (change.kind === "changed") {
    return `target level ${change.fromTargetLevel} to ${change.toTargetLevel}`;
  }
  const level = change.toTargetLevel ?? change.fromTargetLevel;
  return level === null ? "" : `target level ${level}`;
}

export function DiffChangeList({ changes }: { changes: PathChange[] }) {
  return (
    <ul className="space-y-2">
      {changes.map((change) => {
        const { label, Icon } = kindMeta[change.kind];
        return (
          <li key={`${change.kind}-${change.skillId}`} className="flex gap-2 text-sm">
            <Icon aria-hidden className="mt-0.5 size-4 shrink-0 text-primary" />
            <span>
              <span className="font-medium">
                {label} {change.name}
              </span>
              {levelText(change) && (
                <span className="text-muted-foreground">, {levelText(change)}</span>
              )}
              . {change.reason}
            </span>
          </li>
        );
      })}
    </ul>
  );
}
