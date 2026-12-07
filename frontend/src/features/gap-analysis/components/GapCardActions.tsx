import { X } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import type { GapCard } from "@/types";

import { useGapChange, type GapAction } from "../api";

/** Approve / Reject for suggestions, Undo for rejected ones, and remove on every card. */
export function GapCardActions({ card, labelled }: { card: GapCard; labelled?: boolean }) {
  const change = useGapChange();
  const run = (action: GapAction, done: string) =>
    change.mutate(
      { skillId: card.skillId, action },
      {
        onSuccess: (message) => toast.success(message ?? done),
        onError: (e) => toast.error(e.message),
      },
    );
  return (
    <div className="flex items-center gap-1.5">
      {card.status === "suggested" && (
        <>
          <Button
            size="xs"
            variant="outline"
            disabled={change.isPending}
            onClick={() => run("reject", `${card.name} rejected`)}
          >
            Reject
          </Button>
          <Button
            size="xs"
            disabled={change.isPending}
            onClick={() => run("approve", `${card.name} approved and added to your gap`)}
          >
            Approve
          </Button>
        </>
      )}
      {card.status === "rejected" && (
        <Button
          size="xs"
          variant="link"
          className="h-auto px-0"
          onClick={() => run("undo", `${card.name} is back for review`)}
        >
          Undo
        </Button>
      )}
      {card.removable && card.status !== "rejected" && (
        <Button
          size={labelled ? "xs" : "icon-xs"}
          variant={labelled ? "outline" : "ghost"}
          className="text-muted-foreground hover:border-destructive/40 hover:text-destructive"
          aria-label={`Remove ${card.name} from the gap`}
          disabled={change.isPending}
          onClick={() => run("remove", `${card.name} removed from your gap`)}
        >
          <X aria-hidden />
          {labelled && "Remove from gap"}
        </Button>
      )}
    </div>
  );
}
