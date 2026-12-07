// Mock only. The study plan: GET …/schedule, PUT …/schedule (hours a day and study days),
// POST …/schedule/recalculate (accept the later finish date after missed days).
import { ApiError } from "@/api/client";
import type { ScheduleUpdate, ScheduleView } from "@/types";

import { mockRead, mockWrite, takeMissed } from "../core/mode";
import { scenario, updateScenario } from "../core/scenario";
import { route } from "../route";
import { isoDay, studyDaysBack, today } from "./dates";
import { hoursLeftNow, planBasis } from "./left";
import { DEFAULT_PLAN, HOUR_CHOICES, currentPlan, scheduleView } from "./view";

/** 422 unless hours are one of the choices and the days are 1–7 distinct weekdays. */
function validate(u: ScheduleUpdate): void {
  const fields: Record<string, string> = {};
  if (!HOUR_CHOICES.includes(u.hoursPerDay)) fields.hoursPerDay = "Pick one of the hour choices.";
  const days = Array.isArray(u.days) ? u.days : [];
  const valid = days.every((d) => Number.isInteger(d) && d >= 0 && d <= 6);
  if (!days.length || !valid || new Set(days).size !== days.length)
    fields.days = "Pick at least one study day.";
  if (Object.keys(fields).length) throw new ApiError(422, "Check your study plan.", fields);
}

/** The plan from today, with the hours left now: setting it or recalculating starts it again. */
function startPlan(hoursPerDay: number, days: number[]): void {
  const leftAtStart = hoursLeftNow() ?? 0;
  const since = isoDay(today());
  updateScenario({ schedule: { hoursPerDay, days, since, leftAtStart, basis: planBasis() } });
}

/** Dev only (?missed=2): the plan started that many study days earlier, nothing done since. */
function applyMissed(): void {
  const n = takeMissed();
  if (!n || hoursLeftNow() === null) return;
  const st = currentPlan() ?? { ...DEFAULT_PLAN, since: "", leftAtStart: 0, basis: "" };
  const since = isoDay(studyDaysBack(today(), n, st.days));
  const leftAtStart = hoursLeftNow() ?? 0;
  updateScenario({ schedule: { ...st, since, leftAtStart, basis: planBasis() } });
}

const fetchSchedule = (): Promise<ScheduleView> =>
  mockRead(() => {
    applyMissed();
    return scheduleView();
  }, 120);

const saveSchedule = (u: ScheduleUpdate): Promise<ScheduleView> =>
  mockWrite(() => {
    validate(u);
    startPlan(
      u.hoursPerDay,
      [...u.days].sort((a, b) => a - b),
    );
    return scheduleView();
  }, 150);

const recalculate = (): Promise<ScheduleView> =>
  mockWrite(() => {
    const st = scenario().schedule ?? { ...DEFAULT_PLAN, since: isoDay(today()) };
    // Keeps the hours and days; only the start moves to today (finished work stays counted).
    startPlan(st.hoursPerDay, st.days);
    return scheduleView();
  }, 150);

export const scheduleRoutes = [
  route("get", "/users/:id/schedule", () => fetchSchedule()),
  route("put", "/users/:id/schedule", ({ body }) => saveSchedule(body as ScheduleUpdate)),
  route("post", "/users/:id/schedule/recalculate", () => recalculate()),
];
