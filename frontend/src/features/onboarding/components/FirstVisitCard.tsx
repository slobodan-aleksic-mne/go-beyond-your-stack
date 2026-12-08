import { Link, useNavigate } from "react-router";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";

import { useSession, useSignIn } from "../api";
import { SkipToDemoButton } from "./SkipToDemoButton";

/** No one signed in: sign in as a saved profile, start the wizard, or skip to the demo. */
export function FirstVisitCard() {
  const session = useSession();
  const signIn = useSignIn();
  const navigate = useNavigate();
  const profiles = session.data?.profiles ?? [];
  if (profiles.length)
    return (
      <section className="mx-auto max-w-md space-y-3 rounded-xl border bg-card p-6">
        <h1 className="text-lg font-semibold">Welcome back</h1>
        <p className="text-sm text-muted-foreground">
          Every profile set up in this browser is saved. Sign in as one, or start a new setup next
          to them.
        </p>
        <ul className="space-y-2">
          {profiles.map((p) => (
            <li key={p.userId}>
              <button
                type="button"
                disabled={signIn.isPending}
                onClick={() =>
                  signIn.mutate(
                    { userId: p.userId },
                    {
                      onSuccess: (s) => void navigate(s.startPage),
                      onError: (e) => toast.error(e.message),
                    },
                  )
                }
                className="flex w-full items-center gap-3 rounded-lg border bg-card px-3 py-2 text-left hover:bg-surface-low focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none disabled:opacity-60"
              >
                <span
                  aria-hidden
                  className="grid size-8 shrink-0 place-items-center rounded-full bg-primary-soft text-sm font-semibold text-accent-foreground"
                >
                  {p.name.charAt(0).toUpperCase()}
                </span>
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-sm font-medium">Sign in as {p.name}</span>
                  <span className="block font-mono text-xs text-muted-foreground">
                    {p.homeStack || "No home stack"}
                  </span>
                </span>
              </button>
            </li>
          ))}
        </ul>
        <div className="flex flex-wrap items-center gap-2">
          <Button asChild>
            <Link to="/start">Start a new setup</Link>
          </Button>
          <SkipToDemoButton />
        </div>
      </section>
    );
  return (
    <section className="mx-auto max-w-md space-y-3 rounded-xl border bg-card p-6">
      <h1 className="text-lg font-semibold">Welcome, let's set up your profile</h1>
      <p className="text-sm text-muted-foreground">
        No profile yet, so the app opens on the onboarding wizard. It takes about a minute.
      </p>
      <div className="flex items-center gap-2">
        <Button asChild>
          <Link to="/start">Start</Link>
        </Button>
        <SkipToDemoButton />
      </div>
    </section>
  );
}
