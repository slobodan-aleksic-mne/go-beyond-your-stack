import { Sparkles } from "lucide-react";
import { useState } from "react";

import { FallbackBanner } from "@/components/FallbackBanner";
import { SourceBadge } from "@/components/SourceBadge";
import { cn } from "@/lib/utils";
import type { ExplainAction, ExplainAnswer, ExplainKind } from "@/types";

import { useExplain } from "../api";

type ExplainMoreProps = { userId: string; skillId: string; actions: ExplainAction[] };

/** "Explain more": fixed questions the AI answers for this step (never free text). An answer
 * stays shown until another is asked; a failed call shows its reason with Retry in place. */
export function ExplainMore({ userId, skillId, actions }: ExplainMoreProps) {
  const explain = useExplain(userId, skillId);
  const [answers, setAnswers] = useState<Partial<Record<ExplainKind, ExplainAnswer>>>({});
  const [shown, setShown] = useState<ExplainKind | null>(null);
  const ask = (kind: ExplainKind) => {
    setShown(kind);
    if (!answers[kind])
      explain.mutate(kind, { onSuccess: (a) => setAnswers((all) => ({ ...all, [kind]: a })) });
  };
  const answer = shown ? answers[shown] : undefined;
  const waiting = explain.isPending && explain.variables === shown;
  return (
    <div className="space-y-2">
      <div className="flex flex-wrap items-center gap-1.5">
        <span className="text-xs text-muted-foreground">Explain more:</span>
        {actions.map((a) => (
          <button
            key={a.kind}
            type="button"
            aria-pressed={shown === a.kind}
            onClick={() => ask(a.kind)}
            className={cn(
              "inline-flex items-center gap-1 rounded-full border px-2.5 py-1 text-xs font-medium focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none",
              shown === a.kind
                ? "border-primary bg-primary-soft text-brand"
                : "bg-card hover:bg-surface-low",
            )}
          >
            <Sparkles aria-hidden className="size-3" /> {a.label}
          </button>
        ))}
      </div>
      {waiting && (
        <p role="status" className="rounded-lg bg-surface-low p-3 text-xs text-muted-foreground">
          The AI is writing an answer…
        </p>
      )}
      {explain.error && !waiting && !answer && (
        <FallbackBanner
          message={explain.error.message}
          onRetry={() => shown && ask(shown)}
          retrying={explain.isPending}
        />
      )}
      {answer && (
        <div
          aria-live="polite"
          className="space-y-1 rounded-lg border border-primary/30 bg-primary-soft/40 p-3"
        >
          <p className="flex flex-wrap items-center gap-2 text-xs font-semibold">
            {answer.title} <SourceBadge source={answer.source} />
          </p>
          <p className="text-xs leading-relaxed">{answer.text}</p>
        </div>
      )}
    </div>
  );
}
