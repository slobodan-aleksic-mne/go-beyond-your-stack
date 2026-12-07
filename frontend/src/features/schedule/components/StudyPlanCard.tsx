import { CalendarCheck, ChevronDown, Clock } from "lucide-react";
import { useEffect, useState } from "react";
import { useLocation } from "react-router";
import { toast } from "sonner";

import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { cn } from "@/lib/utils";
import type { Setting } from "@/types";

import { useSaveStudyPlan, useScheduleStatus, useStudyPlan } from "../api";
import { BehindNotice } from "./BehindNotice";

const chip = (on: boolean) =>
  cn(
    "rounded-full border px-2 py-1 text-xs font-medium focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none disabled:opacity-60",
    on ? "border-primary bg-primary text-primary-foreground" : "bg-card hover:bg-surface-low",
  );

/** Path's study plan: finish date and hours a week over hours a day and study
 * days (each change saves and starts the plan again today); it can fold to one line, and is always open when behind. */
export function StudyPlanCard({ userId }: { userId: string }) {
  const q = useStudyPlan(userId);
  const status = useScheduleStatus(userId);
  const save = useSaveStudyPlan(userId);
  const { hash } = useLocation();
  const [expanded, setExpanded] = useState(true);
  // "Raise my hours" in the bell links here: scroll once the card has loaded.
  useEffect(() => {
    if (hash === "#study-plan" && q.data)
      document.getElementById("study-plan")?.scrollIntoView({ behavior: "smooth" });
  }, [hash, q.data]);
  if (q.isPending) return <LoadingState label="Loading your study plan" />;
  if (q.error) return <ErrorState error={q.error} onRetry={() => q.refetch()} />;
  const { hours, days } = q;
  if (!hours || !days) return null;
  const finish = status.data?.finish ?? null;
  const behind = status.data?.behind ?? null;
  const open = expanded || !!behind;
  const on = days.value;
  const update = (setting: Pick<Setting, "id" | "value">) =>
    save.mutate(setting, { onError: (e) => toast.error(e.message) });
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
          {finish ? `Finishes ${finish.date}` : "Your study plan"}
        </h2>
        <span className="flex-1 font-mono text-[11px] whitespace-nowrap text-muted-foreground">
          {open ? "" : status.data?.perWeek}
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
                {hours.choices.map((c) => (
                  <button
                    key={c.value}
                    type="button"
                    aria-pressed={c.value === hours.value}
                    disabled={save.isPending}
                    className={chip(c.value === hours.value)}
                    onClick={() => update({ id: "study-hours", value: c.value })}
                  >
                    {c.label}
                  </button>
                ))}
              </div>
            </fieldset>
            <fieldset className="space-y-2">
              <legend className="text-xs text-muted-foreground">Study days</legend>
              <div className="flex flex-wrap gap-1">
                {days.choices.map((d) => {
                  const picked = on.includes(d.value);
                  return (
                    <button
                      key={d.value}
                      type="button"
                      aria-pressed={picked}
                      disabled={save.isPending}
                      className={chip(picked)}
                      onClick={() =>
                        update({
                          id: "study-days",
                          value: picked ? on.filter((x) => x !== d.value) : [...on, d.value],
                        })
                      }
                    >
                      {d.label}
                    </button>
                  );
                })}
              </div>
            </fieldset>
          </div>
          {finish && (
            <p className="flex items-center gap-2 rounded-lg bg-primary-soft/60 px-3 py-2 text-xs text-muted-foreground">
              <CalendarCheck aria-hidden className="size-4 text-brand" />
              {finish.text}
            </p>
          )}
          {behind && <BehindNotice userId={userId} behind={behind} />}
        </div>
      )}
    </section>
  );
}
