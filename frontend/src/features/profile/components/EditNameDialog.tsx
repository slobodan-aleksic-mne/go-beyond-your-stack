import { useState } from "react";
import { toast } from "sonner";

import { ApiError } from "@/api/client";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

import { useRename } from "../api";

type EditNameDialogProps = { userId: string; current: string; onClose: () => void };

/** Rename; the API validates the name and its message shows under the field. */
export function EditNameDialog({ userId, current, onClose }: EditNameDialogProps) {
  const [name, setName] = useState(current);
  const rename = useRename(userId);
  const error = rename.error instanceof ApiError ? rename.error.fields.name : undefined;
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-sm">
        <form
          className="space-y-4"
          onSubmit={(e) => {
            e.preventDefault();
            rename.mutate(name, {
              onSuccess: () => {
                toast.success("Name saved");
                onClose();
              },
            });
          }}
        >
          <DialogHeader>
            <DialogTitle>Edit name</DialogTitle>
          </DialogHeader>
          <div className="space-y-1.5">
            <Label htmlFor="profile-name-input">Your name</Label>
            <Input
              id="profile-name-input"
              value={name}
              maxLength={80}
              aria-invalid={!!error}
              onChange={(e) => setName(e.target.value)}
            />
            {error && <p className="text-xs text-danger">{error}</p>}
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={onClose}>
              Cancel
            </Button>
            <Button type="submit" disabled={rename.isPending}>
              Save name
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
