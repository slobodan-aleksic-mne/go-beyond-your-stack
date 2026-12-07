import { Check, Circle, CircleDashed, Flag, Lock, Play, Sparkles } from "lucide-react";

import { cn } from "@/lib/utils";
import type { SkillTreeNode, SkillTreeNodeState } from "@/types";

import { NODE_H } from "./treeLayout";

const look: Record<SkillTreeNodeState, { Icon: typeof Check; className: string; icon: string }> = {
  have: {
    Icon: Check,
    className: "border-success/60 bg-success-soft",
    icon: "bg-success text-white rounded-full p-0.5",
  },
  done: {
    Icon: Check,
    className: "border-success bg-success-soft",
    icon: "bg-success text-white rounded-full p-0.5",
  },
  in_progress: {
    Icon: CircleDashed,
    className: "border-warning bg-warning-soft",
    icon: "text-warning",
  },
  partly: {
    Icon: CircleDashed,
    className: "border-warning/70 bg-warning-soft",
    icon: "text-warning",
  },
  ready: {
    Icon: Play,
    className: "border-primary bg-surface-lowest",
    icon: "bg-primary text-white rounded-full p-0.5",
  },
  locked: {
    Icon: Lock,
    className: "border-dashed bg-surface-low text-muted-foreground",
    icon: "text-muted-foreground",
  },
  in_gap: {
    Icon: Circle,
    className: "border-primary bg-surface-lowest",
    icon: "text-brand",
  },
  suggested: {
    Icon: Sparkles,
    className: "border-dashed border-warning/80 bg-warning-soft/50",
    icon: "text-warning",
  },
  goal: { Icon: Flag, className: "border-primary bg-primary text-primary-foreground", icon: "" },
};

type TreeNodeProps = {
  node: SkillTreeNode;
  box: { leftPct: number; widthPct: number; top: number };
  selected: boolean;
  related: boolean;
  dimmed: boolean;
  onSelect: () => void;
};

/** One skill in the tree; its look comes from the API's state. */
export function TreeNode({ node, box, selected, related, dimmed, onSelect }: TreeNodeProps) {
  const { Icon, className, icon } = look[node.state];
  return (
    <button
      type="button"
      aria-pressed={selected}
      aria-label={`${node.name}, ${node.caption}`}
      onClick={onSelect}
      style={{ left: `${box.leftPct}%`, width: `${box.widthPct}%`, top: box.top, height: NODE_H }}
      className={cn(
        "absolute flex items-center gap-2 rounded-md border px-2 text-left transition-[opacity,box-shadow] duration-100 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none",
        className,
        selected && "ring-2 ring-primary",
        related && "ring-1 ring-primary/60",
        dimmed && "opacity-35",
      )}
    >
      <Icon aria-hidden className={cn("size-4 shrink-0", icon)} />
      <span className="min-w-0">
        <span className="block truncate font-mono text-[11px] font-medium">{node.name}</span>
        <span className="block truncate text-[10px] opacity-75">{node.caption}</span>
      </span>
    </button>
  );
}
