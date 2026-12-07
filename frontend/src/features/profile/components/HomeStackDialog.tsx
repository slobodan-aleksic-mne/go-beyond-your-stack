import { useState } from "react";
import { toast } from "sonner";

import { API, ApiError } from "@/api/client";
import { HomeStackCardView } from "@/components/HomeStackCardView";
import { SearchSelect } from "@/components/SearchSelect";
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

import { useSetHomeStack } from "../api";

type HomeStackDialogProps = { userId: string; current: string; onClose: () => void };

/** Change the home stack: a language, or a framework under it, from the API's list. */
export function HomeStackDialog({ userId, current, onClose }: HomeStackDialogProps) {
  const [stack, setStack] = useState(current);
  const save = useSetHomeStack(userId);
  const error = save.error instanceof ApiError ? save.error : null;
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-sm">
        <form
          className="space-y-4"
          onSubmit={(e) => {
            e.preventDefault();
            save.mutate(stack, {
              onSuccess: () => {
                toast.success(`${stack} is now your home stack`);
                onClose();
              },
            });
          }}
        >
          <DialogHeader>
            <DialogTitle>Home stack</DialogTitle>
            <DialogDescription>
              The language you know best, and the framework under it if you have one (Python /
              Django). Every goal is measured from the language.
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-1.5">
            <Label htmlFor="home-stack">Language or framework</Label>
            <SearchSelect
              id="home-stack"
              url={`${API}/home-stacks`}
              value={stack}
              selectedLabel={stack || undefined}
              placeholder="Search a language or framework"
              rich
              invalid={!!error}
              onChange={setStack}
            />
            {error && (
              <p className="text-xs text-danger">{error.fields.homeStack ?? error.message}</p>
            )}
            <HomeStackCardView stack={stack} />
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={onClose}>
              Cancel
            </Button>
            <Button type="submit" disabled={!stack || stack === current || save.isPending}>
              Save home stack
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
