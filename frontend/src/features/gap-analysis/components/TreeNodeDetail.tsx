import { SourceBadge } from "@/components/SourceBadge";
import type { GapCard, SkillTreeNode } from "@/types";

import { GapCardActions } from "./GapCardActions";

type TreeNodeDetailProps = {
  node: SkillTreeNode;
  /** The API's card for this skill (state, carry-over, level, actions); none for home skills. */
  card: GapCard | undefined;
  needs: string;
  unlocks: string;
};

/** The clicked skill: what it needs and unlocks, why it is here, and Remove / Approve / Reject. */
export function TreeNodeDetail({ node, card, needs, unlocks }: TreeNodeDetailProps) {
  return (
    <div role="status" className="space-y-2 rounded-lg border bg-surface-low/60 p-3 text-sm">
      <div className="flex flex-wrap items-center gap-2">
        <h3 className="font-mono font-semibold">{card?.name ?? node.name}</h3>
        {card && <SourceBadge source={card.source} />}
        <span className="text-xs text-muted-foreground">{card?.stateLabel ?? node.caption}</span>
        {card && (
          <span className="font-mono text-[11px] text-muted-foreground">{card.level.text}</span>
        )}
        {card && (
          <div className="ml-auto">
            <GapCardActions card={card} labelled />
          </div>
        )}
      </div>
      <p className="text-xs text-muted-foreground">
        Needs {needs || "nothing new"} · unlocks {unlocks || "nothing further"}.
      </p>
      {card?.carry && (
        <p className="text-xs">
          <span className="font-medium">
            {card.carry.from} → {card.carry.to}:
          </span>{" "}
          {card.carry.text}
        </p>
      )}
      {card?.newConcept && <p className="text-xs">{card.newConcept}</p>}
      {card?.priority && (
        <p className="text-xs text-muted-foreground">
          <span className="font-medium text-foreground">Why here:</span> {card.priority.reason}
        </p>
      )}
    </div>
  );
}
