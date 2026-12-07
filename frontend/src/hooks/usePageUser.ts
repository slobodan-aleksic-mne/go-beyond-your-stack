import { useOutletContext } from "react-router";

import type { CurrentUser } from "@/types";

/** The signed-in demo user, provided by AppLayout once /api/me answered. */
export function usePageUser(): CurrentUser {
  return useOutletContext<CurrentUser>();
}
