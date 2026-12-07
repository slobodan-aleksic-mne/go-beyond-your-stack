import { Navigate } from "react-router";

import { LoadingState } from "@/components/LoadingState";
import { useMe } from "@/features/onboarding/api";

/** First visit opens the onboarding wizard; afterwards the app opens on the Profile. */
export function HomeRedirect() {
  const { data, isPending } = useMe();
  if (isPending)
    return (
      <div className="mx-auto max-w-2xl p-8">
        <LoadingState label="Loading" />
      </div>
    );
  return <Navigate to={data ? "/profile" : "/start"} replace />;
}
