import { Check, RotateCcw, X } from "lucide-react";

import { Button } from "@/components/ui/button";

import { cn } from "@/lib/utils";
import type { Quiz, QuizResult } from "@/types";

type QuizReviewProps = {
  questions: Quiz["questions"];
  answers: Record<string, string>;
  result: QuizResult;
  /** A new attempt: same questions, new order. Optional; the level stands either way. */
  onRetry: () => void;
};

/** The wizard's last screen: the API's score and level, then each question with the right
 * answer, and for a miss what was picked and why. */
export function QuizReview({ questions, answers, result, onRetry }: QuizReviewProps) {
  const textOf = (qid: string, oid: string | undefined) =>
    questions.find((q) => q.id === qid)?.options.find((o) => o.id === oid)?.text ?? "";
  return (
    <div className="space-y-4">
      <div className="rounded-xl bg-primary-soft/60 px-4 py-3 text-center">
        <p className="text-xs font-medium text-muted-foreground">Your level</p>
        <p className="font-mono text-4xl font-semibold text-brand">{result.suggestedLevel}</p>
        <p className="mt-1 text-sm text-balance">{result.text}</p>
        {result.correct < result.total && (
          <Button size="xs" variant="outline" className="mt-2" onClick={onRetry}>
            <RotateCcw aria-hidden /> Try again
          </Button>
        )}
      </div>
      <ol className="space-y-2">
        {questions.map((q, n) => {
          const item = result.items.find((i) => i.questionId === q.id);
          if (!item) return null;
          return (
            <li key={q.id} className="flex gap-2.5 rounded-lg border px-3 py-2 text-xs">
              <span
                className={cn(
                  "mt-0.5 grid size-4 shrink-0 place-items-center rounded-full",
                  item.correct ? "bg-success text-white" : "bg-danger text-white",
                )}
              >
                {item.correct ? (
                  <Check aria-label="Right" className="size-3" />
                ) : (
                  <X aria-label="Wrong" className="size-3" />
                )}
              </span>
              <div className="min-w-0 space-y-0.5">
                <p className="font-medium">
                  {n + 1}. {q.text}
                </p>
                {!item.correct && (
                  <p className="text-muted-foreground line-through">
                    {textOf(q.id, answers[q.id])}
                  </p>
                )}
                <p className="text-success">{textOf(q.id, item.rightOptionId)}</p>
                {!item.correct && <p className="text-muted-foreground">{item.explanation}</p>}
              </div>
            </li>
          );
        })}
      </ol>
    </div>
  );
}
