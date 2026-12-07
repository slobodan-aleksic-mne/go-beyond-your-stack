import { Check } from "lucide-react";
import { Fragment } from "react";
import { NavLink, useLocation } from "react-router";

import { cn } from "@/lib/utils";

type Step = { to: string; label: string };

/** Gap → Path → Progress as a wizard in the header's centre. Navigation only: the step the page
 * is on is filled, the ones before it are ticked (where you came from, not progress data). */
export function JourneySteps({ steps }: { steps: Step[] }) {
  const { pathname } = useLocation();
  const current = steps.findIndex((s) => pathname.startsWith(s.to));
  return (
    <nav aria-label="Your goal" className="flex items-center">
      <ol className="flex items-center">
        {steps.map((s, i) => (
          <Fragment key={s.to}>
            {i > 0 && (
              <li
                aria-hidden
                className={cn(
                  "mx-1 h-0.5 w-4 rounded-full sm:mx-2 sm:w-10",
                  i <= current ? "bg-primary" : "bg-border",
                )}
              />
            )}
            <li>
              <NavLink
                to={s.to}
                className="group flex items-center gap-1.5 rounded-full py-1 pr-1 pl-1 text-sm whitespace-nowrap focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none sm:pr-2.5"
              >
                {({ isActive }) => (
                  <>
                    <span
                      className={cn(
                        "grid size-6 place-items-center rounded-full border font-mono text-xs",
                        isActive
                          ? "border-2 border-primary bg-card font-semibold text-brand ring-4 ring-primary-soft"
                          : i < current
                            ? "border-primary bg-primary text-primary-foreground"
                            : "bg-card text-muted-foreground group-hover:border-foreground",
                      )}
                    >
                      {i < current ? <Check aria-hidden className="size-3.5" /> : i + 1}
                    </span>
                    <span
                      className={cn(
                        isActive ? "inline" : "hidden sm:inline",
                        isActive
                          ? "font-medium text-foreground"
                          : "text-muted-foreground group-hover:text-foreground",
                      )}
                    >
                      {s.label}
                    </span>
                    {!isActive && <span className="sr-only sm:hidden">{s.label}</span>}
                  </>
                )}
              </NavLink>
            </li>
          </Fragment>
        ))}
      </ol>
    </nav>
  );
}
