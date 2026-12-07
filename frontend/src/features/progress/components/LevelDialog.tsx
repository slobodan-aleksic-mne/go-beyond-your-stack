import { Check } from "lucide-react";
import { useCallback, useState } from "react";
import { toast } from "sonner";

import { LevelPicker } from "@/components/LevelPicker";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { LevelCheck } from "@/types";

import { useSetLevel } from "../api";
import { LevelQuiz } from "./LevelQuiz";

/** Completion is not mastery: right after Mark as done, the user says how well they know the skill. */
export function LevelDialog({ check, onClose }: { check: LevelCheck; onClose: () => void }) {
  const [level, setLevel] = useState(Math.max(check.targetLevel, check.currentLevel));
  const [failed, setFailed] = useState(false);
  const [scored, setScored] = useState(false);
  const onFail = useCallback(() => setFailed(true), []);
  // While the AI is up the quiz sets the level; the picker is only the fallback.
  const quizFirst = check.quiz.available && !failed;
  const save = useSetLevel();
  const option = check.options.find((o) => o.level === level);
  const keep = `Keep level ${check.currentLevel}`;
  const apply = () =>
    save.mutate(
      { skillId: check.skillId, level },
      {
        onSuccess: () => {
          toast.success(`${check.name} set to level ${level}`);
          onClose();
        },
        onError: (e) => toast.error(e.message),
      },
    );
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent
        // Start at the question, not at "Decide later".
        onOpenAutoFocus={(e) => {
          e.preventDefault();
          (e.currentTarget as HTMLElement).focus();
        }}
        className="max-h-[90vh] gap-5 overflow-y-auto bg-card sm:max-w-md"
      >
        <DialogHeader className="gap-2">
          <p className="flex w-fit items-center gap-1 rounded-full bg-success/10 px-2.5 py-0.5 text-xs font-medium text-success">
            <Check aria-hidden className="size-3.5" /> Step finished
          </p>
          <DialogTitle className="text-xl leading-snug text-balance break-words">
            How well do you know {check.name} now?
          </DialogTitle>
          <DialogDescription className="leading-relaxed">
            {quizFirst && scored
              ? "Save the level your answers gave you, or try again."
              : quizFirst
                ? `Finishing a step is not the same as mastering it. ${check.quiz.text}`
                : `Finishing a step is not the same as mastering it, so your level only changes if you say so. This step aimed for level ${check.targetLevel}.`}
          </DialogDescription>
        </DialogHeader>
        {check.quiz.available && !failed ? (
          <LevelQuiz
            skillId={check.skillId}
            onScored={(l) => {
              if (l !== null) setLevel(l);
              setScored(l !== null);
            }}
            onFail={onFail}
          />
        ) : (
          <>
            <div className="space-y-2.5 rounded-xl border p-4">
              <p className="flex justify-between text-[11px] font-medium text-muted-foreground">
                <span>1 · basics</span>
                <span>5 · expert</span>
              </p>
              <LevelPicker
                label={`${check.name} level`}
                value={level}
                onChange={setLevel}
                size="md"
              />
              <p className="text-center font-mono text-[11px] text-muted-foreground">
                {check.note}
              </p>
            </div>
            <p className="text-xs text-muted-foreground">
              {failed
                ? "The AI quiz is unavailable right now, so pick your level yourself."
                : check.quiz.text}
            </p>
          </>
        )}
        {/* Stacked full width, so a long skill name has the whole row before it wraps. */}
        <DialogFooter className="sticky -bottom-6 z-10 -mx-6 -mb-6 flex flex-col gap-2 border-t bg-card px-6 py-4 sm:flex-col sm:justify-start">
          {(!quizFirst || scored) && option && option.action !== keep && (
            <Button
              className="h-auto min-h-10 w-full py-2 text-center whitespace-normal"
              onClick={apply}
              disabled={save.isPending}
            >
              {option.action}
            </Button>
          )}
          <Button variant="ghost" className="w-full text-muted-foreground" onClick={onClose}>
            {quizFirst && !scored ? "Decide later" : keep}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
