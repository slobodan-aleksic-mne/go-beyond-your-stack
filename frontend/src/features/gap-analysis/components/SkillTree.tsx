import { Target } from "lucide-react";
import { useState } from "react";

import { ChangeGoalDialog } from "@/components/change-goal/ChangeGoalDialog";
import { Button } from "@/components/ui/button";
import { usePageUser } from "@/hooks/usePageUser";
import type { GapCard, SkillTree as Tree } from "@/types";

import { TreeEdges } from "./TreeEdges";
import { TreeLegend } from "./TreeLegend";
import { TreeNode } from "./TreeNode";
import { TreeNodeDetail } from "./TreeNodeDetail";
import { HEADER_H, nodeBox, treeHeight } from "./treeLayout";

type SkillTreeProps = {
  tree: Tree;
  /** The API's note on how the gap and the built path relate. */
  note: string | null;
  /** The API's cards, shown (with their actions) when their node is clicked. */
  cards: GapCard[];
};

/** The API's skill tree. Clicking a skill highlights what it needs and what it unlocks. */
export function SkillTree({ tree, note, cards }: SkillTreeProps) {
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
          <p className="text-xs text-muted-foreground">
            The same skills as a map. Click one to see what it needs and unlocks.
          </p>
          {note && <p className="text-xs text-brand">{note}</p>}
        </div>
        <Button size="xs" variant="outline" onClick={() => setChanging(true)}>
          <Target aria-hidden /> Change goal
        </Button>
      </div>
      <TreeLegend />
      {changing && (
        <ChangeGoalDialog
          userId={user.userId}
          initialType="stack"
          onClose={() => setChanging(false)}
        />
      )}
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
      {current && (
        <TreeNodeDetail
          node={current}
          card={cards.find((c) => c.skillId === current.id)}
          needs={current.needs.map(nameOf).join(", ")}
          unlocks={current.unlocks.map(nameOf).join(", ")}
        />
      )}
    </section>
  );
}
