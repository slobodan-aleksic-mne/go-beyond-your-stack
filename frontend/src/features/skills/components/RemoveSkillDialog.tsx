import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

type RemoveSkillDialogProps = {
  name: string;
  /** The API's warning: which skills build on this one and go with it. */
  warning: string;
  pending: boolean;
  onConfirm: () => void;
  onClose: () => void;
};

/** Asks before removing a skill others build on (Python takes Django with it). */
export function RemoveSkillDialog({
  name,
  warning,
  pending,
  onConfirm,
  onClose,
}: RemoveSkillDialogProps) {
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-sm">
        <DialogHeader>
          <DialogTitle>Remove {name}?</DialogTitle>
          <DialogDescription>{warning}</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button type="button" variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button type="button" variant="destructive" disabled={pending} onClick={onConfirm}>
            Remove all
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
