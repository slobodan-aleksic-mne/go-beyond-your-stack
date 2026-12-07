import { CalendarCheck, ChevronDown, Clock } from "lucide-react";
import { useEffect, useState } from "react";
import { useLocation } from "react-router";
import { toast } from "sonner";

import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { cn } from "@/lib/utils";
import type { ScheduleUpdate } from "@/types";

import { useSaveSchedule, useSchedule } from "../api";
import { BehindNotice } from "./BehindNotice";

const chip = (on: boolean) =>
  cn(
    "rounded-full border px-2 py-1 text-xs font-medium focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none disabled:opacity-60",
    on ? "border-primary bg-primary text-primary-foreground" : "bg-card hover:bg-surface-low",
  );

/** Path's study plan: finish date and hours a week over hours a day and study
 * days (each change saves and starts the plan again today); it can fold to one line, and is always open when behind. */
export function StudyPlanCard({ userId }: { userId: string }) {
  const q = useSchedule(userId);
  const save = useSaveSchedule(userId);
  const { hash } = useLocation();
  const [expanded, setExpanded] = useState(true);
  // "Raise my hours" in the bell links here: scroll once the card has loaded.
  useEffect(() => {
    if (hash === "#study-plan" && q.data)
      document.getElementById("study-plan")?.scrollIntoView({ behavior: "smooth" });
  }, [hash, q.data]);
  if (q.isPending) return <LoadingState label="Loading your study plan" />;
  if (q.error) return <ErrorState error={q.error} onRetry={() => q.refetch()} />;
  const plan = q.data;
  const open = expanded || !!plan.behind;
  const on = plan.days.filter((d) => d.on).map((d) => d.id);
  const update = (u: Partial<ScheduleUpdate>) =>
    save.mutate(
      { hoursPerDay: plan.hoursPerDay, days: on, ...u },
      { onError: (e) => toast.error(e.message) },
    );
  return (
    <section
      id="study-plan"
      aria-labelledby="study-plan-title"
      className="scroll-mt-32 space-y-4 rounded-xl border bg-card px-4 py-3"
    >
      <button
        type="button"
        aria-expanded={open}
        aria-controls="study-plan-body"
        onClick={() => setExpanded(!open)}
        className="flex w-full flex-wrap items-center gap-x-3 gap-y-1 rounded-lg text-left focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
      >
        <h2 id="study-plan-title" className="flex items-center gap-2 text-sm font-semibold">
          <Clock aria-hidden className="size-4 text-brand" />
          {plan.finish ? `Finishes ${plan.finish.date}` : "Your study plan"}
        </h2>
        <span className="flex-1 font-mono text-[11px] whitespace-nowrap text-muted-foreground">
          {open ? "" : plan.perWeek}
        </span>
        <span className="flex items-center gap-1 text-xs font-medium text-brand">
          {open ? "Close" : "Change"}
          <ChevronDown aria-hidden className={cn("size-4", open && "rotate-180")} />
        </span>
      </button>
      {open && (
        <div id="study-plan-body" className="space-y-4">
          <div className="grid gap-4 sm:max-lg:grid-cols-2">
            <fieldset className="space-y-2">
              <legend className="text-xs text-muted-foreground">Hours a day</legend>
              <div className="flex flex-wrap gap-1">
                {plan.choices.map((c) => (
                  <button
                    key={c.value}
                    type="button"
                    aria-pressed={c.value === plan.hoursPerDay}
                    disabled={save.isPending}
                    className={chip(c.value === plan.hoursPerDay)}
                    onClick={() => update({ hoursPerDay: c.value })}
                  >
                    {c.label}
                  </button>
                ))}
              </div>
            </fieldset>
            <fieldset className="space-y-2">
              <legend className="text-xs text-muted-foreground">Study days</legend>
              <div className="flex flex-wrap gap-1">
                {plan.days.map((d) => (
                  <button
                    key={d.id}
                    type="button"
                    aria-pressed={d.on}
                    disabled={save.isPending}
                    className={chip(d.on)}
                    onClick={() =>
                      update({ days: d.on ? on.filter((x) => x !== d.id) : [...on, d.id] })
                    }
                  >
                    {d.label}
                  </button>
                ))}
              </div>
            </fieldset>
          </div>
          {plan.finish && (
            <p className="flex items-center gap-2 rounded-lg bg-primary-soft/60 px-3 py-2 text-xs text-muted-foreground">
              <CalendarCheck aria-hidden className="size-4 text-brand" />
              {plan.finish.text}
            </p>
          )}
          {plan.behind && <BehindNotice userId={userId} behind={plan.behind} />}
        </div>
      )}
    </section>
  );
}
