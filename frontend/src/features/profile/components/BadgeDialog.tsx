import { BadgeList } from "@/components/BadgeList";
import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

import { usePathBadges } from "../api";

type BadgeDialogProps = { userId: string; path: string; onClose: () => void };

/** The badges of the path a profile badge was earned on, as Progress listed them. */
export function BadgeDialog({ userId, path, onClose }: BadgeDialogProps) {
  const { data, error, isPending, refetch } = usePathBadges(userId, path);
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Badges{data ? ` · ${data.title}` : ""}</DialogTitle>
          <DialogDescription>
            {data ? `${data.earned} of ${data.total} earned on this path` : "Loading"}
          </DialogDescription>
        </DialogHeader>
        {isPending ? (
          <LoadingState label="Loading badges" />
        ) : error ? (
          <ErrorState error={error} onRetry={() => refetch()} />
        ) : (
          <BadgeList badges={data.items} />
        )}
      </DialogContent>
    </Dialog>
  );
}
