import { cn } from "@/lib/utils";
import type { SkillTree } from "@/types";

import { NODE_H, nodeBox, treeHeight } from "./treeLayout";

type TreeEdgesProps = { tree: SkillTree; selected: string | null };

/** Lines between nodes, in a 1000-wide box stretched to the tree's width. */
export function TreeEdges({ tree, selected }: TreeEdgesProps) {
  const height = treeHeight(tree.rows);
  const cols = tree.columns.length;
  const byId = new Map(tree.nodes.map((n) => [n.id, n]));
  return (
    <svg
      aria-hidden
      className="pointer-events-none absolute inset-0 h-full w-full"
      viewBox={`0 0 1000 ${height}`}
      preserveAspectRatio="none"
    >
      {tree.edges.map((edge) => {
        const from = byId.get(edge.from);
        const to = byId.get(edge.to);
        if (!from || !to) return null;
        const a = nodeBox(from.column, cols, from.row);
        const b = nodeBox(to.column, cols, to.row);
        const x1 = (a.leftPct + a.widthPct) * 10;
        const x2 = b.leftPct * 10;
        const y1 = a.top + NODE_H / 2;
        const y2 = b.top + NODE_H / 2;
        const mid = (x1 + x2) / 2;
        // Parent and child in one column (JavaScript → TypeScript): a bracket on their left edge.
        const left = a.leftPct * 10;
        const d =
          from.column === to.column
            ? `M ${left} ${y1} C ${left - 14} ${y1}, ${left - 14} ${y2}, ${left} ${y2}`
            : `M ${x1} ${y1} C ${mid} ${y1}, ${mid} ${y2}, ${x2} ${y2}`;
        const lit = selected !== null && (edge.from === selected || edge.to === selected);
        return (
          <path
            key={`${edge.from}-${edge.to}`}
            d={d}
            fill="none"
            vectorEffect="non-scaling-stroke"
            strokeWidth={lit ? 2 : 1.25}
            strokeDasharray={edge.kind === "prerequisite" ? undefined : "4 4"}
            className={cn(
              "transition-colors",
              edge.kind === "suggested" && !lit
                ? "stroke-warning/70"
                : lit
                  ? "stroke-primary"
                  : "stroke-primary/50",
              selected !== null && !lit && "opacity-30",
            )}
          />
        );
      })}
    </svg>
  );
}
