import type { KeyboardEvent, RefObject } from "react";

type ListKeys = {
  count: number;
  active: number;
  setActive: (index: number) => void;
  /** Row height in px, to keep the active row in view. */
  row: number;
  listRef: RefObject<HTMLElement | null>;
  onEnter: () => void;
};

const STEPS: Record<string, number> = { ArrowDown: 1, ArrowUp: -1, PageDown: 8, PageUp: -8 };

/** Arrow, page and Enter keys for a dropdown list: moves the active row and scrolls it in view. */
export function useListKeys({ count, active, setActive, row, listRef, onEnter }: ListKeys) {
  const move = (step: number) => {
    if (!count) return;
    const next = Math.min(count - 1, Math.max(0, active + step));
    setActive(next);
    const el = listRef.current;
    if (!el) return;
    if (next * row < el.scrollTop) el.scrollTop = next * row;
    else if ((next + 1) * row > el.scrollTop + el.clientHeight)
      el.scrollTop = (next + 1) * row - el.clientHeight;
  };
  return (e: KeyboardEvent) => {
    const step = STEPS[e.key];
    if (step !== undefined) {
      e.preventDefault();
      move(step);
    } else if (e.key === "Enter") {
      e.preventDefault();
      onEnter();
    }
  };
}
