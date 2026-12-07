// Mock only. The job titles a role can have (GET /api/v1/job-titles): general names only, never a
// stack ("Backend Engineer", not "Backend Engineer, Go"); the linked skills say what it used.
import raw from "../core/roles.json";

export const JOB_TITLES: string[] = raw.jobTitles;

/** The listed title for this text (case and spaces ignored), or null when it is not listed. */
export function jobTitleOf(value: string): string | null {
  const v = value.trim().replace(/\s+/g, " ").toLowerCase();
  return JOB_TITLES.find((t) => t.toLowerCase() === v) ?? null;
}
