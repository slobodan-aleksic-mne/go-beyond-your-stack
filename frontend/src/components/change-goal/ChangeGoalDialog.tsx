import { ArrowLeft, ArrowRight, Check } from "lucide-react";
import { useState } from "react";
import { useNavigate } from "react-router";
import { toast } from "sonner";

import { ErrorState } from "@/components/ErrorState";
import { GoalPicker } from "@/components/GoalPicker";
import { PathChangeColumns } from "@/components/PathChangeColumns";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { GoalChoice, GoalType } from "@/types";

import { useGoalOptions, useGoalPreview, useSwitchGoal } from "./api";
import { GoalPreviewList } from "./GoalPreviewList";

/** Change goal in two steps: pick a role, project or new stack, then review the API's dry run of
 * the next path version (kept, added, dropped) and approve it. Used on Profile and Progress. */
type ChangeGoalDialogProps = { userId: string; initialType: GoalType; onClose: () => void };

export function ChangeGoalDialog({ userId, initialType, onClose }: ChangeGoalDialogProps) {
  const [type, setType] = useState<GoalType>(initialType);
  const [choice, setChoice] = useState<GoalChoice | null>(null);
  // Step 1 picks a goal; step 2 shows the dry run, and only Approve switches.
  const [reviewing, setReviewing] = useState(false);
  const options = useGoalOptions();
  const preview = useGoalPreview(userId, choice?.type === type ? choice : null);

  const switchGoal = useSwitchGoal();
  const navigate = useNavigate();
  // Only the open tab's choice counts: a project typed earlier is not switched to from "New stack".
  const picked = choice?.type === type ? choice : null;
  const save = () =>
    picked &&
    switchGoal.mutate(picked, {
      onSuccess: () => {
        toast.success("Goal switched. Review the skills for it.");
        onClose();
        void navigate("/gap");
      },
      onError: (e) => toast.error(e.message),
    });
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent
        className={`max-h-[90dvh] overflow-y-auto ${reviewing ? "sm:max-w-3xl" : "sm:max-w-lg"}`}
      >
        <DialogHeader>
          <DialogTitle>{reviewing ? "Review the impact" : "Change your goal"}</DialogTitle>
          <DialogDescription className="sr-only">
            Pick a role, a project or a new stack and preview what happens to your path.
          </DialogDescription>
        </DialogHeader>
        {options.error && <ErrorState error={options.error} onRetry={() => options.refetch()} />}
        {!reviewing && picked && preview.error && (
          <p role="alert" className="text-sm text-danger">
            {preview.error.message}
          </p>
        )}
        {!reviewing && options.data && (
          <GoalPicker
            idPrefix="goal"
            type={type}
            value={choice}
            stacks={options.data.stacks}
            projectExamples={options.data.projectExamples}
            homeStack={options.data.homeStack}
            userId={userId}
            onType={setType}
            onChange={setChoice}
          />
        )}
        {reviewing && picked && preview.data && (
          <div className="space-y-3">
            <p className="text-sm text-muted-foreground">
              Nothing changes until you approve. Finished work always stays done.
            </p>
            {preview.data.change ? (
              <>
                <p className="flex flex-wrap items-center gap-2 text-sm">
                  <span className="rounded-full bg-primary-soft px-2 py-0.5 font-mono text-[11px] font-medium text-brand">
                    {preview.data.change.version}
                  </span>
                  {preview.data.change.reason}
                </p>
                <PathChangeColumns change={preview.data.change} />
              </>
            ) : (
              <GoalPreviewList preview={preview.data} />
            )}
          </div>
        )}
        {!reviewing && picked && preview.data?.isCurrent && (
          <p className="text-sm text-muted-foreground">This is your current goal.</p>
        )}
        <DialogFooter>
          {reviewing ? (
            <>
              <Button variant="outline" onClick={() => setReviewing(false)}>
                <ArrowLeft aria-hidden /> Back
              </Button>
              <Button onClick={save} disabled={switchGoal.isPending}>
                <Check aria-hidden /> Approve and switch goal
              </Button>
            </>
          ) : (
            <>
              <Button variant="outline" onClick={onClose}>
                Cancel
              </Button>
              <Button
                onClick={() => setReviewing(true)}
                disabled={!picked || !preview.data || preview.data.isCurrent}
              >
                Review the impact <ArrowRight aria-hidden />
              </Button>
            </>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
