import { Sparkles } from "lucide-react";

import { useStackSuggestions } from "@/api/useStackSuggestions";
import { DistanceBadge } from "@/components/DistanceBadge";
import { FallbackBanner } from "@/components/FallbackBanner";
import { SourceBadge } from "@/components/SourceBadge";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

type Props = {
  description: string;
  homeStack: string;
  /** The signed-in user; none in the onboarding wizard. */
  userId?: string;
  value: string | undefined;
  onChange: (stackId: string) => void;
};

/** "Build it with": the AI suggests stacks for the project (top pick selected); any other stack
 * can be picked instead. The project's extra skills are suggested on Gap. */
export function ProjectStackPicker({ description, homeStack, userId, value, onChange }: Props) {
  const suggest = useStackSuggestions();
  const run = () =>
    suggest.mutate(
      { description, homeStack, userId },
      {
        onSuccess: (d) => {
          const best = d.stacks.find((s) => s.best);
          if (best) onChange(best.stackId);
        },
      },
    );
  const data = suggest.data;
  return (
    <div className="space-y-2">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="text-sm font-medium">
          Build it with{" "}
          <span className="font-normal text-muted-foreground">
            · the AI suggests a stack; you can pick another
          </span>
        </p>
        <Button
          size="xs"
          variant="outline"
          disabled={!description.trim() || suggest.isPending}
          onClick={run}
        >
          <Sparkles aria-hidden />
          {suggest.isPending ? "Suggesting…" : data ? "Suggest again" : "Suggest a stack"}
        </Button>
      </div>
      {suggest.error && <p className="text-xs text-danger">{suggest.error.message}</p>}
      {data?.notice && (
        <FallbackBanner message={data.notice} onRetry={run} retrying={suggest.isPending} />
      )}
      {!data && (
        <p className="text-xs text-muted-foreground">
          Optional: without one, the project is built with a default stack you can change later.
        </p>
      )}
      {data && (
        <div role="radiogroup" aria-label="Build it with" className="space-y-2">
          {data.stacks.map((s) => (
            <button
              key={s.stackId}
              type="button"
              role="radio"
              aria-checked={value === s.stackId}
              onClick={() => onChange(s.stackId)}
              className={cn(
                "flex w-full items-start gap-3 rounded-lg border px-3 py-2.5 text-left hover:bg-surface-low focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none",
                value === s.stackId && "border-primary bg-primary-soft/60 hover:bg-primary-soft/60",
              )}
            >
              <span
                aria-hidden
                className={cn(
                  "mt-0.5 flex size-4 shrink-0 items-center justify-center rounded-full border",
                  value === s.stackId && "border-primary",
                )}
              >
                {value === s.stackId && <span className="size-2 rounded-full bg-primary" />}
              </span>
              <span className="min-w-0 flex-1 space-y-0.5">
                <span className="flex flex-wrap items-center gap-1.5">
                  <span className="font-mono text-sm font-medium">{s.label}</span>
                  <DistanceBadge distance={s.distance} />
                  <SourceBadge
                    source={data.source}
                    label={
                      data.source === "ai"
                        ? s.best
                          ? "Best fit · AI"
                          : "Suggested by AI"
                        : undefined
                    }
                  />
                </span>
                <span className="block text-xs text-muted-foreground">{s.reason}</span>
              </span>
            </button>
          ))}
          {data.others.length > 0 && (
            <p className="flex flex-wrap items-center gap-1.5 text-xs text-muted-foreground">
              Other stacks:
              {data.others.map((o) => (
                <button
                  key={o.stackId}
                  type="button"
                  aria-pressed={value === o.stackId}
                  onClick={() => onChange(o.stackId)}
                  className="rounded-full border bg-card px-2 py-0.5 font-mono text-[11px] text-foreground hover:bg-surface-low focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none aria-pressed:border-primary aria-pressed:bg-primary-soft"
                >
                  {o.label}
                </button>
              ))}
            </p>
          )}
          <p className="text-xs text-muted-foreground">
            Your gap starts with that stack's skills. The extra skills your project needs are
            suggested there, and you approve each one.
          </p>
        </div>
      )}
    </div>
  );
}
