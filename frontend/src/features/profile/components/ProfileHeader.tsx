import { Home, Pencil } from "lucide-react";
import { useState } from "react";
import { Link } from "react-router";

import { ErrorState } from "@/components/ErrorState";
import { StackLogo } from "@/components/StackLogo";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";

import { useProfile } from "../api";
import { BadgeDialog } from "./BadgeDialog";
import { EditNameDialog } from "./EditNameDialog";
import { HomeStackDialog } from "./HomeStackDialog";

/** Name, home stack, what the profile drives, badges, and four facts from the API. */
export function ProfileHeader({ userId }: { userId: string }) {
  const { data, error, isPending, refetch } = useProfile(userId);
  const [editing, setEditing] = useState(false);
  const [homeOpen, setHomeOpen] = useState(false);
  // The path whose badges are open in the dialog.
  const [badgePath, setBadgePath] = useState<string | null>(null);
  if (isPending)
    return <Skeleton role="status" aria-label="Loading your profile" className="h-48 rounded-xl" />;
  if (error) return <ErrorState error={error} onRetry={() => refetch()} />;
  return (
    <section aria-labelledby="profile-name" className="overflow-hidden rounded-xl border bg-card">
      <div className="flex items-start gap-4 p-5">
        <span
          aria-hidden
          className="flex size-14 shrink-0 items-center justify-center rounded-full bg-primary text-xl font-semibold text-primary-foreground"
        >
          {data.displayName.charAt(0)}
        </span>
        <div className="min-w-0 flex-1 space-y-1.5">
          <div className="flex flex-wrap items-center gap-2">
            <h1 id="profile-name" className="text-xl font-semibold break-words">
              {data.displayName}
            </h1>
            <button
              type="button"
              title="Change your home stack"
              onClick={() => setHomeOpen(true)}
              className="inline-flex items-center gap-1 rounded-md border px-1.5 py-0.5 font-mono text-[11px] hover:border-primary hover:text-primary focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
            >
              <Home aria-hidden className="size-3" />
              <span className="sr-only">Home stack: </span>
              {data.homeStack || "Set your home stack"}
              <span className="sr-only"> (change)</span>
            </button>
            <Button
              size="icon-xs"
              variant="ghost"
              aria-label="Edit name"
              onClick={() => setEditing(true)}
            >
              <Pencil aria-hidden />
            </Button>
          </div>
          <p className="text-sm text-muted-foreground">{data.tagline}</p>
          {(data.badges.length > 0 || data.badgesToEarn) && (
            <ul aria-label="Badges" className="flex flex-wrap gap-1.5 pt-1">
              {data.badges.map((b) => (
                <li key={b.pathId}>
                  <button
                    type="button"
                    title={b.hint}
                    aria-label={b.hint}
                    onClick={() => setBadgePath(b.pathId)}
                    className="relative grid size-9 place-items-center rounded-md hover:bg-surface-low focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
                  >
                    <StackLogo slug={b.icon} className="size-6" />
                    <span className="absolute -right-1 -bottom-1 grid size-4 place-items-center rounded-full bg-warning font-mono text-[9px] font-semibold text-white">
                      {b.earned}
                    </span>
                  </button>
                </li>
              ))}
              {data.badgesToEarn && (
                <li>
                  <Link
                    to="/progress"
                    className="inline-flex rounded-full border border-dashed px-2 py-0.5 text-[11px] text-muted-foreground hover:text-foreground"
                  >
                    {data.badgesToEarn}
                  </Link>
                </li>
              )}
            </ul>
          )}
        </div>
      </div>
      <dl className="grid grid-cols-2 border-t sm:grid-cols-4">
        {data.facts.map((f, i) => (
          <div
            key={f.label}
            className={`space-y-0.5 px-5 py-3 ${i % 2 === 1 ? "border-l" : ""} ${i >= 2 ? "border-t sm:border-t-0" : ""} ${i === 2 ? "sm:border-l" : ""}`}
          >
            <dt className="text-[11px] text-muted-foreground">{f.label}</dt>
            <dd className="text-base font-semibold">{f.value}</dd>
            <dd className="text-[11px] text-muted-foreground">{f.note}</dd>
          </div>
        ))}
      </dl>
      {editing && (
        <EditNameDialog
          userId={userId}
          current={data.displayName}
          onClose={() => setEditing(false)}
        />
      )}
      {badgePath && (
        <BadgeDialog userId={userId} path={badgePath} onClose={() => setBadgePath(null)} />
      )}
      {homeOpen && (
        <HomeStackDialog
          userId={userId}
          current={data.homeStack}
          onClose={() => setHomeOpen(false)}
        />
      )}
    </section>
  );
}
