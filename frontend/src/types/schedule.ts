/** You're behind the study plan: what happened and the new finish date, all from the API. */
export type ScheduleBehind = {
  title: string;
  text: string;
  plannedFinish: string;
  newFinish: string;
  /** "To still finish Thu 14 Jan, study about 2 h a day." or null when that is not realistic. */
  keepDate: string | null;
};

/** The study plan's outcome, in each progress report: hours a week, the finish date and a
 * behind notice. The plan itself is the study-hours and study-days settings. */
export type ScheduleStatus = {
  perWeek: string;
  /** Null without a built path. */
  finish: { date: string; text: string } | null;
  behind: ScheduleBehind | null;
};
