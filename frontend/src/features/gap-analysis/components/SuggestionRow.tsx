import { Check, X } from "lucide-react";
import { toast } from "sonner";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { formatLevel } from "@/lib/format";
import type { GapItem, SkillSource } from "@/types";

import { useApproveSuggestion, useRemoveGapSkill } from "../api";

// The page already says the list comes from the AI, so only other origins are named.
const originLabel: Record<SkillSource, string> = {
  ai: "",
  custom: "Added by you. ",
  graph: "From the skill graph. ",
};

type SuggestionRowProps = { userId: string; item: GapItem };

export function SuggestionRow({ userId, item }: SuggestionRowProps) {
  const approve = useApproveSuggestion(userId);
  const remove = useRemoveGapSkill(userId);
  const pending = item.status === "suggested";
  const busy = approve.isPending || remove.isPending;

  return (
    <li
      className={
        pending
          ? "rounded-lg border border-dashed border-primary/50 bg-accent/40 p-4"
          : "rounded-lg border bg-card p-4"
      }
    >
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0 space-y-1">
          <h3 className="font-medium">{item.name}</h3>
          <p className="text-sm text-muted-foreground">
            {originLabel[item.source]}
            {item.currentLevel === null ? "Not started" : `Now ${formatLevel(item.currentLevel)}`},
            target {formatLevel(item.targetLevel)}.
          </p>
        </div>
        {pending && <Badge variant="outline">Waiting for your approval</Badge>}
      </div>
      <p className="mt-2 text-sm">{item.reason}</p>
      <div className="mt-3 flex flex-wrap gap-2">
        {pending && (
          <Button
            size="sm"
            aria-label={`Approve ${item.name}`}
            disabled={busy}
            onClick={() =>
              approve.mutate(item.skillId, {
                onSuccess: () =>
                  toast.success(`${item.name} approved. It now counts toward your path.`),
                onError: (error) => toast.error(`${item.name} not approved: ${error.message}`),
              })
            }
          >
            <Check aria-hidden />
            Approve
          </Button>
        )}
        <Button
          size="sm"
          variant="ghost"
          aria-label={`Remove ${item.name}`}
          disabled={busy}
          onClick={() =>
            remove.mutate(item.skillId, {
              onSuccess: () => toast.success(`${item.name} removed from your gap`),
              onError: (error) => toast.error(`${item.name} not removed: ${error.message}`),
            })
          }
        >
          <X aria-hidden />
          Remove
        </Button>
      </div>
    </li>
  );
}
