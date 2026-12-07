import { Check } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";

import { useChecklist, useMarkDone } from "../api";

type MarkDoneButtonProps = { userId: string; skillId: string; name: string; onDone: () => void };

/** Unlocks when the API says the checklist is complete; changes progress only, never the level. */
export function MarkDoneButton({ userId, skillId, name, onDone }: MarkDoneButtonProps) {
  const checklist = useChecklist(userId, skillId);
  const markDone = useMarkDone();
  const ready = checklist.data?.canMarkDone ?? false;
  return (
    <div className="flex flex-wrap items-center justify-end gap-3">
      {checklist.data && !ready && (
        <span className="text-xs text-muted-foreground">Tick every item first</span>
      )}
      <Button
        disabled={!ready || markDone.isPending}
        onClick={() =>
          markDone.mutate(skillId, {
            onSuccess: () => {
              toast.success(`${name} marked as done`);
              onDone();
            },
            onError: (e) => toast.error(e.message),
          })
        }
      >
        <Check aria-hidden /> {markDone.isPending ? "Saving…" : "Mark as done"}
      </Button>
    </div>
  );
}
