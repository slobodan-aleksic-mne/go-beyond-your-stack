import { Plus, Target } from "lucide-react";
import { useState, type ReactNode } from "react";

import { ChangeGoalDialog } from "@/components/change-goal/ChangeGoalDialog";
import { Button } from "@/components/ui/button";
import { usePageUser } from "@/hooks/usePageUser";
import type { GapCard, SkillTree as Tree } from "@/types";

import { TreeEdges } from "./TreeEdges";
import { TreeLegend } from "./TreeLegend";
import { TreeNode } from "./TreeNode";
import { TreeNodeDetail } from "./TreeNodeDetail";
import { HEADER_H, nodeBox, treeHeight } from "./treeLayout";

/** A stack goal can add skills from the tree; a role or project goal adds them below its list. */
type SkillTreeProps =
  | {
      tree: Tree;
      variant: "stack";
      /** The API's note on how the gap and the built path relate. */
      note?: string | null;
      /** False once the path is built: the gap is read-only and the coach replans. */
      canAdd: boolean;
      addOpen: boolean;
      onToggleAdd: () => void;
      addPanel: ReactNode;
      /** The API's cards, shown (with their actions) when their node is clicked. */
      cards: GapCard[];
    }
  | { tree: Tree; variant: "review" };

const subtitle = {
  stack: "Click a skill to see what it needs and unlocks, and to remove or approve it.",
  review: "Suggestions show dashed until you approve them; rejected ones leave the tree.",
};

/** The API's skill tree. Clicking a skill highlights what it needs and what it unlocks. */
export function SkillTree(props: SkillTreeProps) {
  const { tree, variant } = props;
  const user = usePageUser();
  const [selected, setSelected] = useState<string | null>(null);
  const [changing, setChanging] = useState(false);
  const current = tree.nodes.find((n) => n.id === selected) ?? null;
  const linked = new Set([...(current?.needs ?? []), ...(current?.unlocks ?? [])]);
  const nameOf = (id: string) => tree.nodes.find((n) => n.id === id)?.name ?? "";
  const cols = tree.columns.length;
  return (
    <section aria-labelledby="tree-title" className="space-y-4 rounded-xl border bg-card p-5">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="space-y-1">
          <h2 id="tree-title" className="text-sm font-semibold">
            Skill tree
          </h2>
          <p className="text-xs text-muted-foreground">{subtitle[variant]}</p>
          {props.variant === "stack" && props.note && (
            <p className="text-xs text-brand">{props.note}</p>
          )}
        </div>
        {props.variant === "stack" && (
          <div className="flex flex-wrap items-center gap-2">
            <Button size="xs" variant="outline" onClick={() => setChanging(true)}>
              <Target aria-hidden /> Change goal
            </Button>
            <Button
              size="xs"
              aria-expanded={props.addOpen}
              disabled={!props.canAdd}
              onClick={props.onToggleAdd}
            >
              <Plus aria-hidden /> Add skill to gap
            </Button>
          </div>
        )}
      </div>
      <TreeLegend variant={variant} />
      {changing && (
        <ChangeGoalDialog
          userId={user.userId}
          initialType="stack"
          onClose={() => setChanging(false)}
        />
      )}
      {props.variant === "stack" && props.addOpen && props.addPanel}
      <p className="text-[11px] text-muted-foreground sm:hidden">
        Swipe sideways to see the whole tree.
      </p>
      <div className="overflow-x-auto">
        <div className="relative min-w-[46rem]" style={{ height: treeHeight(tree.rows) }}>
          {tree.columns.map((c, i) => (
            <div
              key={c.id}
              className="absolute top-0 bottom-0 rounded-lg bg-surface-low/70"
              style={{ left: `${(i * 100) / cols + 0.5}%`, width: `${100 / cols - 1}%` }}
            >
              <p
                className="flex items-center px-3 font-mono text-[11px] text-muted-foreground"
                style={{ height: HEADER_H }}
              >
                {c.title}
              </p>
            </div>
          ))}
          <TreeEdges tree={tree} selected={selected} />
          {tree.nodes.map((node) => (
            <TreeNode
              key={node.id}
              node={node}
              box={nodeBox(node.column, cols, node.row)}
              selected={node.id === selected}
              related={linked.has(node.id)}
              dimmed={selected !== null && node.id !== selected && !linked.has(node.id)}
              onSelect={() => setSelected(node.id === selected ? null : node.id)}
            />
          ))}
        </div>
      </div>
      {current && props.variant === "stack" ? (
        <TreeNodeDetail
          node={current}
          card={props.cards.find((c) => c.skillId === current.id)}
          needs={current.needs.map(nameOf).join(", ")}
          unlocks={current.unlocks.map(nameOf).join(", ")}
        />
      ) : (
        <p role="status" className="min-h-4 text-xs text-muted-foreground">
          {current &&
            `${current.name}: needs ${current.needs.map(nameOf).join(", ") || "nothing new"} · unlocks ${current.unlocks.map(nameOf).join(", ") || "nothing further"}.`}
        </p>
      )}
    </section>
  );
}
