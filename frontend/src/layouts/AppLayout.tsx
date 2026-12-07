import { NavLink, Outlet, ScrollRestoration } from "react-router";

import { BrandMark } from "@/components/BrandMark";
import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { ThemeToggle } from "@/components/ThemeToggle";
import { AiMenu } from "@/features/ai/components/AiMenu";
import { FirstVisitCard } from "@/features/onboarding/components/FirstVisitCard";
import { ScheduleBell } from "@/features/schedule/components/ScheduleBell";
import { SignOutButton } from "@/features/onboarding/components/SignOutButton";
import { useJourney } from "@/features/journey/api";
import { useMe } from "@/features/onboarding/api";
import { cn } from "@/lib/utils";

import { JourneySteps } from "./JourneySteps";

const steps = [
  { to: "/gap", label: "Gap" },
  { to: "/path", label: "Path" },
  { to: "/progress", label: "Progress" },
];

/** Header (navigation, the AI chip with its on/off menu, user) and the page. */
export function AppLayout() {
  const me = useMe();
  const user = me.data;
  const journey = useJourney(user?.userId);
  const active = journey.data?.active === true;
  return (
    <>
      {/* Every navigation starts at the top; Back returns to where the page was. */}
      <ScrollRestoration />
      <header className="sticky top-0 z-30 border-b bg-card shadow-[0_1px_3px_rgb(0_0_0/0.04)]">
        {/* Top row: the product mark, then AI status and the user (portal look). */}
        <div className="mx-auto flex h-16 max-w-[1200px] items-center justify-between gap-3 px-4 sm:px-6">
          <BrandMark />
          <div className="flex items-center gap-2 sm:gap-3">
            {user && active && <ScheduleBell userId={user.userId} />}
            {user && <AiMenu userId={user.userId} />}
            {user ? (
              <div className="flex items-center gap-0.5 rounded-full border bg-card py-0.5 pr-0.5 pl-0.5 sm:pl-1">
                <span
                  aria-hidden
                  className="grid size-8 place-items-center rounded-full bg-primary text-sm font-semibold text-primary-foreground"
                >
                  {user.displayName.charAt(0).toUpperCase()}
                </span>
                <span className="hidden max-w-32 truncate pr-1.5 pl-1 text-sm font-medium sm:inline">
                  {user.displayName}
                </span>
                <ThemeToggle />
                <SignOutButton />
              </div>
            ) : (
              <ThemeToggle />
            )}
          </div>
        </div>
        {/* Second row: Profile as a tab, and Gap → Path → Progress as a wizard in the centre. */}
        {user && (
          <div className="border-t">
            <div className="mx-auto grid h-12 max-w-[1200px] grid-cols-[1fr_auto_1fr] items-center gap-2 px-4 sm:px-6">
              <nav aria-label="Main">
                <NavLink
                  to="/profile"
                  className={({ isActive }) =>
                    cn(
                      "rounded-lg px-3 py-1.5 text-sm font-medium whitespace-nowrap focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none",
                      isActive
                        ? "bg-primary-soft text-brand"
                        : "text-muted-foreground hover:text-foreground",
                    )
                  }
                >
                  Profile
                </NavLink>
              </nav>
              {/* Gap, Path and Progress belong to an active goal; the API says whether there is one. */}
              {active ? <JourneySteps steps={steps} /> : <span />}
              <span />
            </div>
          </div>
        )}
      </header>
      <main className="mx-auto max-w-[1200px] px-4 py-6 sm:px-6 sm:py-8">
        {me.isPending ? (
          <LoadingState label="Loading" />
        ) : me.error ? (
          <ErrorState error={me.error} onRetry={() => me.refetch()} />
        ) : user ? (
          <Outlet context={user} />
        ) : (
          <FirstVisitCard />
        )}
      </main>
    </>
  );
}
