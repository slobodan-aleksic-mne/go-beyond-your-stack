import type { ReactNode } from "react";

import { useHomeStackCard } from "@/api/useHomeStackCard";
import type { HomeStackCard } from "@/types";

type HomeStackCardViewProps = {
  stack: string;
  /** Replaces the skill chips, e.g. with years and level for each skill (onboarding). */
  skills?: (skills: HomeStackCard["skills"]) => ReactNode;
};

/** The chosen home stack under its picker: what it is, its distances and the skills it stands
 * for, like the chosen goal stack's card. */
export function HomeStackCardView({ stack, skills }: HomeStackCardViewProps) {
  const card = useHomeStackCard(stack);
  if (!stack) return null;
  if (card.isPending) return <div className="h-24 animate-pulse rounded-lg bg-surface-low" />;
  if (card.isError) return <p className="text-xs text-danger">{card.error.message}</p>;
  const c = card.data;
  return (
    <div className="flex items-start gap-3 rounded-lg border border-primary bg-primary-soft/60 px-3.5 py-3 ring-1 ring-primary/40">
      {/* The chosen mark, as on the chosen goal stack's card. */}
      <span
        aria-hidden
        className="mt-0.5 flex size-4 shrink-0 items-center justify-center rounded-full border border-primary"
      >
        <span className="size-2 rounded-full bg-primary" />
      </span>
      <div className="min-w-0 flex-1 space-y-1">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <span className="text-sm font-medium">{c.label}</span>
          <span className="rounded-full bg-card px-2 py-0.5 text-[11px] text-muted-foreground">
            {c.kind}
          </span>
        </div>
        <p className="text-xs text-muted-foreground">{c.description}</p>
        <p className="font-mono text-[11px] text-foreground/80">{c.summary}</p>
        {skills ? (
          skills(c.skills)
        ) : (
          <div className="flex flex-wrap gap-1.5 pt-1.5">
            <span className="sr-only">Skills: </span>
            {c.skills.map((s) => (
              <span
                key={s.skillId}
                className="rounded-md border bg-card px-1.5 py-0.5 text-[11px] text-muted-foreground"
              >
                {s.name}
              </span>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
