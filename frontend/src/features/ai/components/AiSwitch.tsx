import { Sparkles } from "lucide-react";
import { toast } from "sonner";

import { cn } from "@/lib/utils";

import { useAiStatus, useSetAi } from "../api";

/** "AI assistance" on or off. Off shows what every AI spot does when the LLM fails: the
 * labelled template or skill-graph answer, never a broken page. */
export function AiSwitch({ userId }: { userId: string }) {
  const status = useAiStatus(userId);
  const set = useSetAi(userId);
  const on = status.data?.enabled ?? true;
  return (
    <div className="flex items-start gap-3 rounded-lg border bg-surface-low p-3">
      <Sparkles
        aria-hidden
        className={cn("mt-0.5 size-4 shrink-0", on ? "text-brand" : "text-muted-foreground")}
      />
      <div className="min-w-0 flex-1">
        <p id="ai-switch-label" className="text-sm font-medium">
          AI assistance
        </p>
        <p className="text-xs text-muted-foreground">
          {on
            ? "On: each step gets a longer lesson, explain-more answers and a level quiz, written by the AI."
            : "Off: steps show their template note and you pick your level yourself. Everything else works."}
        </p>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={on}
        aria-labelledby="ai-switch-label"
        disabled={!status.data || set.isPending}
        onClick={() =>
          set.mutate(!on, {
            onSuccess: (s) => toast(s.value ? "AI assistance is on" : "AI assistance is off"),
            onError: (e) => toast.error(e.message),
          })
        }
        className={cn(
          "relative inline-flex h-6 w-11 shrink-0 items-center rounded-full transition-colors focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none disabled:opacity-60",
          on ? "bg-primary" : "bg-border",
        )}
      >
        <span
          aria-hidden
          className={cn(
            "inline-block size-5 rounded-full bg-white shadow transition-transform",
            on ? "translate-x-5.5" : "translate-x-0.5",
          )}
        />
      </button>
    </div>
  );
}
