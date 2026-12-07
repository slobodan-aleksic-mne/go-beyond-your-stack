import { cn } from "@/lib/utils";
import type { Distance } from "@/types";

const tone: Record<Distance, string> = {
  close: "bg-success-soft text-success",
  medium: "bg-warning-soft text-warning",
  far: "bg-danger-soft text-danger",
};
const name: Record<Distance, string> = { close: "Close", medium: "Medium", far: "Far" };

/** Distance from the home stack (STACK_TIERS): green close, amber medium, red far; none when
 * there is no home stack to measure from. */
export function DistanceBadge({ distance, label }: { distance: Distance | null; label?: string }) {
  if (!distance) return null;
  return (
    <span
      className={cn(
        "inline-flex shrink-0 rounded-full px-2 py-0.5 text-[11px] font-medium",
        tone[distance],
      )}
    >
      {label ?? name[distance]}
    </span>
  );
}
