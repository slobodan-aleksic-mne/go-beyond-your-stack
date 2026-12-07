// Mock only. The user's settings (GET …/settings, PATCH …/settings/{setting_id}: ai-assistance,
// study-hours, study-days) and POST …/schedule-restarts (accept the later finish date).
import { ApiError } from "@/api/client";
import type { Setting, ScheduleStatus, SettingList } from "@/types";

import { aiOff, mockRead, mockWrite, setAiOff, takeMissed } from "../core/mode";
import { scenario, updateScenario } from "../core/scenario";
import { created, route } from "../route";
import { isoDay, studyDaysBack, today } from "./dates";
import { hoursLeftNow, planBasis } from "./left";
import { DEFAULT_PLAN, HOUR_CHOICES, currentPlan, planSettings, scheduleView } from "./view";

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

/** The plan's outcome, for each progress report (sync: called inside its read). */
export function scheduleStatus(): ScheduleStatus {
  applyMissed();
  return scheduleView();
}

const settings = (): Setting[] => [
  { id: "ai-assistance", value: !aiOff(), choices: [] },
  ...planSettings(),
];

const invalid = (field: string, text: string) =>
  new ApiError(422, "Check your study plan.", { value: text, [field]: text });

/** PATCH …/settings/{setting_id} { value }: one setting; a study setting starts the plan again. */
function updateSetting(id: string, value: unknown): Promise<Setting> {
  return mockWrite(() => {
    const plan = currentPlan() ?? DEFAULT_PLAN;
    if (id === "ai-assistance") {
      if (typeof value !== "boolean") throw new ApiError(422, "Send true or false.");
      setAiOff(!value);
    } else if (id === "study-hours") {
      if (typeof value !== "number" || !HOUR_CHOICES.includes(value))
        throw invalid("hoursPerDay", "Pick one of the hour choices.");
      startPlan(value, plan.days);
    } else if (id === "study-days") {
      const days = Array.isArray(value) ? (value as unknown[]) : [];
      const valid = days.every(
        (d) => Number.isInteger(d) && (d as number) >= 0 && (d as number) <= 6,
      );
      if (!days.length || !valid || new Set(days).size !== days.length)
        throw invalid("days", "Pick at least one study day.");
      startPlan(
        plan.hoursPerDay,
        [...(days as number[])].sort((a, b) => a - b),
      );
    } else throw new ApiError(404, "There is no such setting.");
    const saved = settings().find((s) => s.id === id);
    if (!saved) throw new ApiError(404, "There is no such setting.");
    return saved;
  }, 150);
}

const recalculate = (): Promise<ScheduleStatus> =>
  mockWrite(() => {
    const st = scenario().schedule ?? { ...DEFAULT_PLAN, since: isoDay(today()) };
    // Keeps the hours and days; only the start moves to today (finished work stays counted).
    startPlan(st.hoursPerDay, st.days);
    return scheduleView();
  }, 150);

export const scheduleRoutes = [
  route("get", "/v1/users/:id/settings", () =>
    mockRead((): SettingList => ({ items: settings() }), 80),
  ),
  route("patch", "/v1/users/:id/settings/:setting", ({ params, body }) =>
    updateSetting(params.setting ?? "", (body as { value?: unknown } | null)?.value),
  ),
  created("/v1/users/:id/schedule-restarts", () => recalculate()),
];
