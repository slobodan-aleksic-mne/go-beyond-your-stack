import { CalendarDays } from "lucide-react";

import type { WeekPlan } from "@/types";

type WeekPlanCardProps = { plan: WeekPlan; onOpen: (skillId: string) => void };

/** 'Your next two weeks': the API's plan from the hours per week (shown by the study plan above
 * it), in path order. */
export function WeekPlanCard({ plan, onOpen }: WeekPlanCardProps) {
  return (
    <section aria-labelledby="week-plan" className="space-y-3 rounded-xl border bg-card p-4">
      <h2 id="week-plan" className="flex items-center gap-2 text-sm font-semibold">
        <CalendarDays aria-hidden className="size-4 text-brand" />
        Your next two weeks
      </h2>
      <div className="grid gap-3 sm:max-lg:grid-cols-2">
        {plan.weeks.map((w, i) => (
          <div
            key={w.label}
            className={
              i === 0
                ? "space-y-2 rounded-lg border border-primary/40 bg-primary-soft/40 p-3"
                : "space-y-2 rounded-lg border p-3"
            }
          >
            <p className="flex items-baseline justify-between gap-2">
              <span className="text-xs font-semibold">{w.label}</span>
              <span className="font-mono text-[11px] text-muted-foreground">{w.hours} h</span>
            </p>
            <ul className="space-y-1">
              {w.items.map((it) => (
                <li key={it.skillId} className="flex items-baseline justify-between gap-2 text-xs">
                  <button
                    type="button"
                    onClick={() => onOpen(it.skillId)}
                    className="font-mono underline-offset-2 hover:underline focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
                  >
                    {it.name}
                  </button>
                  <span className="text-right text-muted-foreground">{it.text}</span>
                </li>
              ))}
            </ul>
          </div>
        ))}
      </div>
      <p className="text-xs text-muted-foreground">{plan.later}</p>
    </section>
  );
}
