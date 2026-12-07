/** You're behind the study plan: what happened and the new finish date, all from the API. */
export type ScheduleBehind = {
  title: string;
  text: string;
  plannedFinish: string;
  newFinish: string;
  /** "To still finish Thu 14 Jan, study about 2 h a day." or null when that is not realistic. */
  keepDate: string | null;
};

/** GET /api/users/{id}/schedule: hours a day, study days, the finish date and a behind notice. */
export type ScheduleView = {
  hoursPerDay: number;
  choices: { value: number; label: string }[];
  /** Monday first; `id` is the weekday, 0 = Sunday. */
  days: { id: number; label: string; on: boolean }[];
  perWeek: string;
  /** Null without a built path. */
  finish: { date: string; text: string } | null;
  behind: ScheduleBehind | null;
};

/** PUT /api/users/{id}/schedule: starts the plan again from today. */
export type ScheduleUpdate = { hoursPerDay: number; days: number[] };
