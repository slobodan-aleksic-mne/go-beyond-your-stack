import { Target } from "lucide-react";
import { useState } from "react";

import { ChangeGoalDialog } from "@/components/change-goal/ChangeGoalDialog";
import { Button } from "@/components/ui/button";

/** Sidebar: change the goal from where the work happens. The dialog shows the dry run (what the
 * next path version keeps, adds and drops) and switches only after Approve. */
export function ChangeGoalCard({ userId }: { userId: string }) {
  const [open, setOpen] = useState(false);
  return (
    <section aria-labelledby="change-goal" className="space-y-2 rounded-xl border bg-card p-4">
      <h2 id="change-goal" className="flex items-center gap-2 text-sm font-semibold">
        <Target aria-hidden className="size-4 text-brand" /> Your goal
      </h2>
      <p className="text-xs text-muted-foreground">
        You see what stays done, is added and is dropped before anything changes.
      </p>
      <Button variant="outline" size="sm" className="w-full" onClick={() => setOpen(true)}>
        Change goal
      </Button>
      {open && (
        <ChangeGoalDialog userId={userId} initialType="stack" onClose={() => setOpen(false)} />
      )}
    </section>
  );
}
