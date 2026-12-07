import { CheckIcon } from "lucide-react";
import { useEffect, type RefObject } from "react";

import { cn } from "@/lib/utils";
import type { SelectOption } from "@/types";

export const ROW = 32;
/** A row with a description and a detail line under the label. */
export const RICH_ROW = 64;
const VISIBLE = 8;
const OVERSCAN = 4;

type VirtualOptionListProps = {
  listId: string;
  /** Row height in px: ROW for one line, more for options with description lines. */
  row: number;
  listRef: RefObject<HTMLUListElement | null>;
  items: SelectOption[];
  value: string;
  active: number;
  scrollTop: number;
  hasMore: boolean;
  loadingMore: boolean;
  onScroll: (top: number) => void;
  onNeedMore: () => void;
  onHover: (index: number) => void;
  onPick: (option: SelectOption) => void;
};

/** Only the rows in view are rendered; nearing the end asks for the next page. */
export function VirtualOptionList(props: VirtualOptionListProps) {
  const { listId, row, listRef, items, value, active, scrollTop, hasMore, loadingMore } = props;
  const { onScroll, onNeedMore, onHover, onPick } = props;
  // Compact rows are one line (label and hint), like the skill search: no lines, no indent.
  const rich = row !== ROW;
  const rows = items.length + (hasMore ? 1 : 0);
  const first = Math.max(0, Math.floor(scrollTop / row) - OVERSCAN);
  const last = Math.min(rows, first + VISIBLE + OVERSCAN * 2);
  const nearEnd = hasMore && !loadingMore && last >= items.length - OVERSCAN;
  useEffect(() => {
    if (nearEnd) onNeedMore();
  }, [nearEnd, onNeedMore]);

  return (
    <ul
      id={listId}
      ref={listRef}
      role="listbox"
      aria-setsize={hasMore ? -1 : items.length}
      onScroll={(e) => onScroll(e.currentTarget.scrollTop)}
      className="relative overflow-y-auto"
      style={{ height: Math.min(rows, row === ROW ? VISIBLE : 4) * row }}
    >
      <li aria-hidden style={{ height: rows * row }} className="pointer-events-none" />
      {Array.from({ length: last - first }, (_, k) => first + k).map((i) => {
        const o = items[i];
        const style = { top: i * row, height: row };
        // Each level in (a framework under its language) indents one step.
        const indent = rich && o?.depth ? { paddingLeft: 8 + o.depth * 20 } : {};
        if (!o)
          return (
            <li
              key="more"
              style={style}
              className="absolute inset-x-0 px-2 py-1.5 text-sm text-muted-foreground"
            >
              Loading more…
            </li>
          );
        return (
          <li
            key={o.value}
            id={`${listId}-${i}`}
            role="option"
            aria-selected={o.value === value}
            aria-disabled={o.disabled || undefined}
            aria-posinset={i + 1}
            style={{ ...style, ...indent }}
            onMouseEnter={() => onHover(i)}
            onClick={() => onPick(o)}
            className={cn(
              "absolute inset-x-0 flex cursor-default items-center justify-between gap-2 rounded-sm px-2 text-sm",
              i === active && !o.disabled && "bg-accent text-accent-foreground",
              o.disabled && "text-muted-foreground",
            )}
          >
            <span className="min-w-0 flex-1">
              <span className="block truncate">{o.label}</span>
              {rich && o.description && (
                <span className="block truncate text-xs text-muted-foreground">
                  {o.description}
                </span>
              )}
              {rich && o.detail && (
                <span className="block truncate font-mono text-[11px] text-muted-foreground">
                  {o.detail}
                </span>
              )}
            </span>
            {o.hint && <span className="shrink-0 text-[11px] text-muted-foreground">{o.hint}</span>}
            {o.value === value && <CheckIcon aria-hidden className="size-4 shrink-0" />}
          </li>
        );
      })}
    </ul>
  );
}
