import { useEffect, useState } from "react";

import { SourceBadge } from "@/components/SourceBadge";
import { Button } from "@/components/ui/button";
import { usePageUser } from "@/hooks/usePageUser";
import { cn } from "@/lib/utils";
import type { QuizResult } from "@/types";

import { useAnswerQuiz, useQuiz } from "../api";
import { QuizReview } from "./QuizReview";

type LevelQuizProps = {
  skillId: string;
  /** The API's score gives the level the dialog saves; null again when the user retries. */
  onScored: (level: number | null) => void;
  /** The AI could not write the quiz: the dialog falls back to picking the level. */
  onFail: () => void;
};

/** The AI's level quiz as a wizard, first thing in the level dialog while the AI is up: one
 * question at a time, then the API scores all answers and its level is the one saved. */
export function LevelQuiz({ skillId, onScored, onFail }: LevelQuizProps) {
  const { userId } = usePageUser();
  const [attempt, setAttempt] = useState(1);
  const [at, setAt] = useState(0);
  const [answers, setAnswers] = useState<Record<string, string>>({});
  const [result, setResult] = useState<QuizResult | null>(null);
  const quiz = useQuiz(userId, skillId, true, attempt);
  const check = useAnswerQuiz(userId, skillId);
  useEffect(() => {
    if (quiz.error) onFail();
  }, [quiz.error, onFail]);
  if (quiz.error) return null;
  if (quiz.isPending)
    return (
      <p role="status" className="text-xs text-muted-foreground">
        The AI is writing your quiz…
      </p>
    );
  const qs = quiz.data.questions;
  // Any score gives a level (at least 1); a retry is optional, as often as the user likes.
  const retry = () => {
    setAttempt(attempt + 1);
    setAt(0);
    setAnswers({});
    setResult(null);
    onScored(null);
  };
  if (result)
    return <QuizReview questions={qs} answers={answers} result={result} onRetry={retry} />;
  const q = qs[at];
  if (!q) return null;
  const last = at === qs.length - 1;
  const submit = () =>
    check.mutate(
      { quizId: quiz.data.id, answers },
      {
        onSuccess: (r) => {
          setResult(r);
          onScored(r.suggestedLevel);
        },
      },
    );
  return (
    <div className="space-y-4">
      <div className="space-y-2">
        <p className="flex items-center justify-between text-xs text-muted-foreground">
          <span className="font-medium text-foreground">
            Question {at + 1} of {qs.length}
            <span className="ml-2 font-mono text-[11px] text-brand">level {q.level}</span>
          </span>
          <SourceBadge source={quiz.data.source} />
        </p>
        <div aria-hidden className="flex gap-1">
          {qs.map((x, i) => (
            <span
              key={x.id}
              className={cn(
                "h-1 flex-1 rounded-full",
                i < at || answers[x.id] ? "bg-primary" : i === at ? "bg-primary/40" : "bg-border",
              )}
            />
          ))}
        </div>
      </div>
      <fieldset key={q.id} className="space-y-2">
        <legend className="mb-3 text-base font-semibold text-balance">{q.text}</legend>
        {q.options.map((o) => {
          const picked = answers[q.id] === o.id;
          return (
            <label
              key={o.id}
              className={cn(
                "flex cursor-pointer items-center gap-3 rounded-lg border px-3 py-2.5 text-sm transition-colors has-focus-visible:ring-2 has-focus-visible:ring-ring",
                picked ? "border-primary bg-primary-soft" : "hover:bg-surface-low",
              )}
            >
              <input
                type="radio"
                name={q.id}
                className="size-4 shrink-0 accent-primary"
                checked={picked}
                onChange={() => setAnswers((a) => ({ ...a, [q.id]: o.id }))}
              />
              {o.text}
            </label>
          );
        })}
      </fieldset>
      <div className="flex items-center justify-between gap-2">
        <Button variant="ghost" size="sm" disabled={at === 0} onClick={() => setAt(at - 1)}>
          Back
        </Button>
        <Button
          size="sm"
          disabled={!answers[q.id] || check.isPending}
          onClick={last ? submit : () => setAt(at + 1)}
        >
          {last ? "Submit" : "Next"}
        </Button>
      </div>
      {check.error && <p className="text-xs text-danger">{check.error.message}</p>}
    </div>
  );
}
