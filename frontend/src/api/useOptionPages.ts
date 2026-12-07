import { keepPreviousData, useInfiniteQuery } from "@tanstack/react-query";
import { useDeferredValue } from "react";

import type { OptionPage } from "@/types";

import { query, request } from "./client";

export const OPTION_PAGE_SIZE = 20;

/** A dropdown's options, one page at a time: GET {url}?q=&cursor=&limit=; the API searches. */
export function useOptionPages(url: string, text: string, enabled: boolean) {
  const q = useDeferredValue(text.trim());
  return useInfiniteQuery({
    queryKey: ["options", url, q],
    enabled,
    // Keep the last matches on screen while the next search text loads.
    placeholderData: keepPreviousData,
    initialPageParam: undefined as string | undefined,
    queryFn: ({ pageParam }) =>
      request<OptionPage>(
        // A url may carry its own parameters (e.g. ?home=); the paging ones join them.
        `${url}${query({ q: q || undefined, cursor: pageParam, limit: String(OPTION_PAGE_SIZE) }).replace(/^\?/, url.includes("?") ? "&" : "?")}`,
      ),
    getNextPageParam: (last) => last.nextCursor ?? undefined,
  });
}
