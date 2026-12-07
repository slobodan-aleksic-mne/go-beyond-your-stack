/** One choice a setting offers: an hour count, or a weekday (0 = Sunday). */
export type SettingChoice = { value: number; label: string };

/** A user setting (GET /api/v1/users/{user_id}/settings), changed one at a time with
 * PATCH …/settings/{setting_id} { value }. */
export type Setting =
  /** The AI assistance switch: off, every LLM call fails as in an outage (labelled fallbacks). */
  | { id: "ai-assistance"; value: boolean; choices: SettingChoice[] }
  /** The study plan's hours a day, one of the choices. */
  | { id: "study-hours"; value: number; choices: SettingChoice[] }
  /** The study plan's weekdays; choices Monday first. */
  | { id: "study-days"; value: number[]; choices: SettingChoice[] };

export type SettingId = Setting["id"];

export type SettingList = { items: Setting[] };

/** GET /api/health: the API is up, and whether the LLM provider answers. */
export type Health = { status: "ok"; ai: "online" | "unavailable" };
