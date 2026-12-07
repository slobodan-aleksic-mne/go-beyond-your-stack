// Mock only. Paging for dropdown options: the API matches the search text and returns one page.
import { ApiError } from "@/api/client";
import type { OptionPage, SelectOption } from "@/types";

const MAX = 50;

/** Options whose label contains `q` (case ignored), from `cursor` (an offset), `limit` at a time. */
export function optionPage(
  all: SelectOption[],
  query: Record<string, string | undefined>,
): OptionPage {
  const q = (query.q ?? "").trim().toLowerCase().slice(0, 80);
  const from = Number(query.cursor ?? 0);
  const limit = Number(query.limit ?? 20);
  if (!Number.isInteger(from) || from < 0) throw new ApiError(422, "The cursor is not valid.");
  if (!Number.isInteger(limit) || limit < 1 || limit > MAX)
    throw new ApiError(422, `Ask for 1 to ${MAX} options at a time.`);
  const hits = q ? all.filter((o) => o.label.toLowerCase().includes(q)) : all;
  const items = hits.slice(from, from + limit);
  const next = from + items.length;
  return { items, nextCursor: next < hits.length ? String(next) : null, total: hits.length };
}

/** A search answered in one page (`{ items, nextCursor, total }`), as every paged list is. */
export const onePage = <T>(items: T[]) => ({ items, nextCursor: null, total: items.length });
