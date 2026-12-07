import { ChevronDown } from "lucide-react";
import type { ComponentProps } from "react";

import { cn } from "@/lib/utils";
import type { AiStatus } from "@/types";

type AiStatusChipProps = ComponentProps<"button"> & { status: AiStatus | undefined; open: boolean };

/** 'AI online' / 'AI off' in the header; the trigger of the AI menu (props come from it). */
export function AiStatusChip({ status, open, className, ...rest }: AiStatusChipProps) {
  const online = status?.status === "online";
  return (
    <button
      type="button"
      {...rest}
      className={cn(
        "inline-flex h-7 items-center gap-1.5 rounded-full border bg-card px-2 text-xs font-medium whitespace-nowrap hover:bg-surface-low focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none sm:px-2.5",
        className,
      )}
    >
      <span
        aria-hidden
        className={cn(
          "size-1.5 rounded-full",
          !status ? "bg-border" : online ? "bg-success" : "bg-warning",
        )}
      />
      {status?.label ?? "AI"}
      <ChevronDown
        aria-hidden
        className={cn("hidden size-3 transition-transform sm:block", open && "rotate-180")}
      />
    </button>
  );
}
