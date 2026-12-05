// Display formatting only. Nothing here decides anything about levels, statuses or effort.

const dateFormat = new Intl.DateTimeFormat("en-GB", { dateStyle: "medium", timeStyle: "short" });

export function formatDate(iso: string): string {
  return dateFormat.format(new Date(iso));
}

const levelNames: Record<number, string> = {
  1: "Beginner",
  2: "Basic",
  3: "Working",
  4: "Strong",
  5: "Expert",
};

/** "3 – Working" style label for a 1–5 level. */
export function formatLevel(level: number): string {
  return `${level} – ${levelNames[level] ?? "Unknown"}`;
}

export function formatHours(hours: number): string {
  return hours === 1 ? "about 1 hour" : `about ${hours} hours`;
}
