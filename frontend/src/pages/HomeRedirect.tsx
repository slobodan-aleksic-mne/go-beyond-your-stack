import { Navigate } from "react-router";

import { LoadingState } from "@/components/LoadingState";
import { useSession } from "@/features/onboarding/api";

/** Opens the app where the API says: the wizard on a first visit, Progress in the middle of a path,
 * Profile otherwise. */
export function HomeRedirect() {
  const { data, isPending } = useSession();
  if (isPending)
    return (
      <div className="mx-auto max-w-2xl p-8">
        <LoadingState label="Loading" />
      </div>
    );
  return <Navigate to={data?.startPage ?? "/start"} replace />;
}
