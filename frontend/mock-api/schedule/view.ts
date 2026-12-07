// Mock only. The study plan settings, and in each progress report its finish date and a notice when the user is
// behind it (fewer hours done than the plan's study days since it started). Derived, not stored.
import type { ScheduleStatus } from "@/types";

import { scenario, updateScenario, type StudySchedule } from "../core/scenario";
import { DAY_LABELS, WEEK_ORDER, addDays, dayText, finishDay, hoursText } from "./dates";
import { isoDay, parseDay, studyDays, today } from "./dates";
import { DEFAULT_PLAN } from "../core/stacks/spec";
import { hoursLeftNow, planBasis } from "./left";

export { DEFAULT_PLAN };

export const HOUR_CHOICES = [0.5, 1, 1.5, 2, 3, 4];

/** The stored plan, started again from today when the path or goal changed since it was set. */
export function currentPlan(): StudySchedule | null {
  const st = scenario().schedule;
  const left = hoursLeftNow();
  if (!st || left === null || st.basis === planBasis()) return st ?? null;
  const fresh = { ...st, since: isoDay(today()), leftAtStart: left, basis: planBasis() };
  updateScenario({ schedule: fresh });
  return fresh;
}

function behindOf(st: StudySchedule, left: number, finish: Date): ScheduleStatus["behind"] {
  const now = today();
  const since = parseDay(st.since);
  const short = studyDays(since, now, st.days) * st.hoursPerDay - (st.leftAtStart - left);
  if (short < st.hoursPerDay - 1e-9) return null;
  const missed = Math.floor(short / st.hoursPerDay + 1e-9);
  const planned = finishDay(st.leftAtStart, st.hoursPerDay, st.days, since);
  const room = studyDays(now, addDays(planned, 1), st.days);
  // The smallest hour choice that still makes the planned date (one the user can pick).
  const keep = room ? (HOUR_CHOICES.find((h) => h * room >= left - 1e-9) ?? null) : null;
  return {
    title: `You missed ${missed} study ${missed === 1 ? "day" : "days"}`,
    text: `You're ${hoursText(short)} behind your plan, so you now finish ${dayText(finish)} instead of ${dayText(planned)}.`,
    plannedFinish: dayText(planned),
    newFinish: dayText(finish),
    keepDate:
      keep && keep > st.hoursPerDay
        ? `To still finish ${dayText(planned)}, study about ${hoursText(keep)} a day.`
        : null,
  };
}

/** The study-hours and study-days settings, with the choices each offers. */
export function planSettings() {
  const { hoursPerDay, days } = currentPlan() ?? DEFAULT_PLAN;
  return [
    {
      id: "study-hours" as const,
      value: hoursPerDay,
      choices: HOUR_CHOICES.map((h) => ({ value: h, label: hoursText(h) })),
    },
    {
      id: "study-days" as const,
      value: days,
      choices: WEEK_ORDER.map((id) => ({ value: id, label: DAY_LABELS[id] ?? "" })),
    },
  ];
}

/** The plan's outcome for the progress report: hours a week, finish date, behind notice. */
export function scheduleView(): ScheduleStatus {
  const st = currentPlan();
  const { hoursPerDay, days } = st ?? DEFAULT_PLAN;
  const base = { perWeek: `${hoursText(hoursPerDay * days.length)} a week` };
  const left = hoursLeftNow();
  if (left === null) return { ...base, finish: null, behind: null };
  if (left <= 0)
    return { ...base, finish: { date: "Done", text: "Every step is done." }, behind: null };
  const finish = finishDay(left, hoursPerDay, days, today());
  return {
    ...base,
    finish: {
      date: dayText(finish),
      text: `${hoursText(left)} left at ${hoursText(hoursPerDay)} a day, ${days.length} ${days.length === 1 ? "day" : "days"} a week`,
    },
    behind: st ? behindOf(st, left, finish) : null,
  };
}
