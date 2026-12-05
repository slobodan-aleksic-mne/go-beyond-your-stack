import { useState } from "react";
import { toast } from "sonner";

import { LevelSelect } from "@/components/LevelSelect";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import type { PathStep } from "@/types";

import { useSetSkillLevel } from "../api";

type LevelDialogProps = { userId: string; step: PathStep | null; onClose: () => void };

/** Completion is not mastery: after a step, the user says where they are, separately. */
export function LevelDialog({ userId, step, onClose }: LevelDialogProps) {
  const [level, setLevel] = useState(step?.targetLevel ?? 3);
  const setSkillLevel = useSetSkillLevel(userId);

  if (!step) return null;

  function save() {
    if (!step) return;
    setSkillLevel.mutate(
      { skillId: step.skillId, level },
      {
        onSuccess: () => {
          toast.success(`${step.name} level saved`);
          onClose();
        },
        onError: (error) => toast.error(`Level not saved: ${error.message}`),
      },
    );
  }

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Update your {step.name} level?</DialogTitle>
          <DialogDescription>
            Finishing a step doesn't change your level. If you've reached a new level, save it here.
          </DialogDescription>
        </DialogHeader>
        <div className="space-y-1.5">
          <Label htmlFor="level-dialog-select">Your {step.name} level now</Label>
          <LevelSelect id="level-dialog-select" value={level} onChange={setLevel} />
        </div>
        <DialogFooter>
          <Button variant="ghost" onClick={onClose}>
            Not now
          </Button>
          <Button onClick={save} disabled={setSkillLevel.isPending}>
            Save level
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
