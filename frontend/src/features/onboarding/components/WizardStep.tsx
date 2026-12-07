import { Check, ChevronDown } from "lucide-react";
import type { ReactNode } from "react";

import { AccordionContent, AccordionItem } from "@/components/ui/accordion";
import { cn } from "@/lib/utils";
import { Accordion as AccordionPrimitive } from "radix-ui";

type WizardStepProps = {
  value: string;
  number: number;
  title: string;
  summary: string;
  done: boolean;
  locked: boolean;
  open: boolean;
  children: ReactNode;
};

/** One wizard step: open, collapsed to a one-line summary with Edit, or locked until earlier steps are done. */
export function WizardStep({
  value,
  number,
  title,
  summary,
  done,
  locked,
  open,
  children,
}: WizardStepProps) {
  const collapsed = done && !open;
  return (
    <AccordionItem
      value={value}
      disabled={locked}
      className={cn(
        "rounded-xl border bg-card last:border-b",
        open && "border-primary ring-1 ring-primary/40",
      )}
    >
      <AccordionPrimitive.Header className="flex">
        <AccordionPrimitive.Trigger
          id={`wizard-step-${value}`}
          className="flex min-w-0 flex-1 items-center gap-3 rounded-xl px-4 py-3.5 text-left outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed"
        >
          <span
            aria-hidden
            className={cn(
              "flex size-6 shrink-0 items-center justify-center rounded-full font-mono text-[11px] font-medium",
              collapsed
                ? "bg-success-soft text-success"
                : open
                  ? "bg-primary text-primary-foreground"
                  : "bg-surface-low text-muted-foreground",
            )}
          >
            {collapsed ? <Check className="size-3" /> : number}
          </span>
          <span className="min-w-0 flex-1">
            <span className={cn("block text-sm font-medium", locked && "text-muted-foreground")}>
              {title}
            </span>
            {collapsed && (
              <span className="block truncate font-mono text-xs text-muted-foreground">
                {summary}
              </span>
            )}
          </span>
          {collapsed ? (
            <span className="text-xs font-medium text-brand">Edit</span>
          ) : (
            <ChevronDown
              aria-hidden
              className={cn(
                "size-4 text-muted-foreground transition-transform",
                open && "rotate-180",
              )}
            />
          )}
        </AccordionPrimitive.Trigger>
      </AccordionPrimitive.Header>
      <AccordionContent className="px-4 pb-4 pl-13">{children}</AccordionContent>
    </AccordionItem>
  );
}
