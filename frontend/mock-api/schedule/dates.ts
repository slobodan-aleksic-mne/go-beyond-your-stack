// Mock only. The study plan's date maths: study days between two dates and the day the last
// hour is done. Local calendar days; a plan's start is stored as "YYYY-MM-DD".
export const DAY_LABELS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
/** Monday first, as the day chips show them. */
export const WEEK_ORDER = [1, 2, 3, 4, 5, 6, 0];

const pad = (n: number) => String(n).padStart(2, "0");
export const isoDay = (d: Date) =>
  `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
export function parseDay(s: string): Date {
  const [y = 1970, m = 1, d = 1] = s.split("-").map(Number);
  return new Date(y, m - 1, d);
}
export const addDays = (d: Date, n: number) =>
  new Date(d.getFullYear(), d.getMonth(), d.getDate() + n);
export const today = () => parseDay(isoDay(new Date()));

/** Study days from `from` (included) to `to` (not included). */
export function studyDays(from: Date, to: Date, days: number[]): number {
  let n = 0;
  for (let d = from; d < to; d = addDays(d, 1)) if (days.includes(d.getDay())) n++;
  return n;
}

/** The study day on which `left` hours are done, at `perDay` hours, counting `from` itself. */
export function finishDay(left: number, perDay: number, days: number[], from: Date): Date {
  let d = from;
  let rest = left;
  for (let i = 0; i < 3650; i++, d = addDays(d, 1)) {
    if (!days.includes(d.getDay())) continue;
    rest -= perDay;
    if (rest <= 1e-9) return d;
  }
  return d;
}

/** `n` study days before `from`: where a plan starts when the demo pretends days were missed. */
export function studyDaysBack(from: Date, n: number, days: number[]): Date {
  let d = from;
  for (let k = 0; k < n;) {
    d = addDays(d, -1);
    if (days.includes(d.getDay())) k++;
  }
  return d;
}

export const dayText = (d: Date) =>
  d.toLocaleDateString("en-GB", { weekday: "short", day: "numeric", month: "short" });
export const hoursText = (h: number) => `${Math.round(h * 10) / 10} h`;
