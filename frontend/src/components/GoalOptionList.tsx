import type { ReactNode } from "react";

import { cn } from "@/lib/utils";
import type { GoalOption } from "@/types";

type Choice = GoalOption & { badge?: ReactNode; depth?: number };
type GoalOptionListProps = {
  label: string;
  choices: Choice[];
  value: string | null;
  onChange: (id: string) => void;
};

/**
 * Radio cards for stacks or roles: title, badge, one line on what it is and the API's summary
 * for this user. The target skills show only on the selected card, so the list stays short.
 */
export function GoalOptionList({ label, choices, value, onChange }: GoalOptionListProps) {
  return (
    <div role="radiogroup" aria-label={label} className="space-y-2">
      {choices.map((c) => {
        const selected = c.id === value;
        return (
          <button
            key={c.id}
            type="button"
            role="radio"
            aria-checked={selected}
            onClick={() => onChange(c.id)}
            className={cn(
              "flex items-start gap-3 rounded-lg border px-3.5 py-3 text-left",
              c.depth ? "ml-6 w-[calc(100%-1.5rem)]" : "w-full",
              "hover:bg-surface-low focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none",
              selected &&
                "border-primary bg-primary-soft/60 ring-1 ring-primary/40 hover:bg-primary-soft/60",
            )}
          >
            <span
              aria-hidden
              className={cn(
                "mt-0.5 flex size-4 shrink-0 items-center justify-center rounded-full border",
                selected && "border-primary",
              )}
            >
              {selected && <span className="size-2 rounded-full bg-primary" />}
            </span>
            <span className="min-w-0 flex-1 space-y-1">
              <span className="flex flex-wrap items-center justify-between gap-2">
                <span className="text-sm font-medium">{c.label}</span>
                {c.badge}
              </span>
              <span className="block text-xs text-muted-foreground">{c.description}</span>
              <span className="block font-mono text-[11px] text-foreground/80">{c.summary}</span>
              {selected && (
                <span className="flex flex-wrap gap-1.5 pt-1.5">
                  <span className="sr-only">Target skills: </span>
                  {c.skills.map((s) => (
                    <span
                      key={s.name}
                      className="rounded-md border bg-card px-1.5 py-0.5 text-[11px] text-muted-foreground"
                    >
                      {s.name} · Lv {s.level}
                    </span>
                  ))}
                </span>
              )}
            </span>
          </button>
        );
      })}
    </div>
  );
}
