import { Sparkles } from "lucide-react";
import { useRef } from "react";
import { toast } from "sonner";

import { FallbackBanner } from "@/components/FallbackBanner";
import { SourceBadge } from "@/components/SourceBadge";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";
import type { GapReview, GapSuggestion } from "@/types";

import { useGapChange, type GapAction } from "../api";

type ProjectSuggestionsProps = { review: GapReview; editable: boolean };

/** A project goal's suggested skills: only approved ones join the gap and the path. */
export function ProjectSuggestions({ review, editable }: ProjectSuggestionsProps) {
  return (
    <section aria-labelledby="review-title" className="space-y-3 rounded-xl border bg-card p-5">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h2 id="review-title" className="flex items-center gap-2 text-base font-semibold">
          <Sparkles aria-hidden className="size-4 shrink-0 text-brand" />
          Suggested for your project
        </h2>
        <span className="font-mono text-[11px] text-muted-foreground">{review.counts}</span>
      </div>
      <p className="text-sm text-muted-foreground">{review.text}</p>
      {review.notice && <FallbackBanner message={review.notice} />}
      {review.items.length > 0 && (
        <ul aria-label="Suggested skills" className="space-y-2">
          {review.items.map((s) => (
            <Suggestion key={s.skillId} skill={s} editable={editable} />
          ))}
        </ul>
      )}
    </section>
  );
}

function Suggestion({ skill, editable }: { skill: GapSuggestion; editable: boolean }) {
  const change = useGapChange();
  // The clicked button is replaced by the answer; the focus stays on this suggestion.
  const row = useRef<HTMLLIElement>(null);
  const run = (action: GapAction) =>
    change.mutate(
      { skillId: skill.skillId, action },
      {
        onSuccess: (message) => {
          toast.success(message);
          row.current?.focus();
        },
        onError: (e) => toast.error(e.message),
      },
    );
  const off = !editable || change.isPending;
  return (
    <li
      ref={row}
      tabIndex={-1}
      className={cn(
        "flex flex-wrap items-center gap-3 rounded-lg border px-4 py-3 outline-none focus-visible:ring-2 focus-visible:ring-ring",
        skill.status === "approved" && "border-success/60",
        skill.status === "rejected" && "opacity-70",
      )}
    >
      <div className="min-w-0 flex-1 space-y-0.5">
        <p className="flex flex-wrap items-center gap-2 text-sm font-medium">
          {skill.name}
          <SourceBadge
            source={skill.source}
            label={skill.source === "ai" ? "Suggested by AI" : "From your words"}
          />
        </p>
        <p className="text-xs text-muted-foreground">{skill.note}</p>
      </div>
      {skill.status === "suggested" ? (
        <span className="flex gap-1.5">
          <Button size="xs" variant="outline" disabled={off} onClick={() => run("reject")}>
            Reject<span className="sr-only"> {skill.name}</span>
          </Button>
          <Button size="xs" disabled={off} onClick={() => run("approve")}>
            Approve<span className="sr-only"> {skill.name}</span>
          </Button>
        </span>
      ) : (
        <span className="flex items-center gap-2 text-[11px]">
          <span className={skill.status === "approved" ? "text-success" : "text-muted-foreground"}>
            {skill.status === "approved" ? "Approved" : "Rejected"}
          </span>
          <Button
            size="xs"
            variant="link"
            className="h-auto px-0"
            disabled={off}
            onClick={() => run("undo")}
          >
            Undo<span className="sr-only"> for {skill.name}</span>
          </Button>
        </span>
      )}
    </li>
  );
}
