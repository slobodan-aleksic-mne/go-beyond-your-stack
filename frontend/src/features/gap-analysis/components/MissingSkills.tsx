import { ListChecks, Plus, X } from "lucide-react";
import { useRef, type ReactNode } from "react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import type { StackGap } from "@/types";

import { useGapChange } from "../api";

type MissingSkillsProps = {
  missing: StackGap["missing"];
  /** False once the path is complete: the gap no longer changes. */
  editable: boolean;
  addOpen: boolean;
  onToggleAdd: () => void;
  addPanel: ReactNode;
};

/** The skills missing for the goal, in learning order, each with Remove; "Add skill" at the top.
 * Every value is the API's: level, hours and where the skill comes from. */
export function MissingSkills({ missing, editable, ...add }: MissingSkillsProps) {
  const change = useGapChange();
  // The removed row held the keyboard focus; it goes back to the list's title.
  const title = useRef<HTMLHeadingElement>(null);
  const remove = (skillId: string) =>
    change.mutate(
      { skillId, action: "remove" },
      {
        onSuccess: (message) => {
          toast.success(message);
          title.current?.focus();
        },
        onError: (e) => toast.error(e.message),
      },
    );
  return (
    <section aria-labelledby="missing-title" className="space-y-3 rounded-xl border bg-card p-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2
          id="missing-title"
          ref={title}
          tabIndex={-1}
          className="flex items-center gap-2 text-base font-semibold outline-none"
        >
          <ListChecks aria-hidden className="size-4 shrink-0 text-brand" />
          {missing.title}
        </h2>
        <Button
          size="sm"
          aria-expanded={add.addOpen}
          disabled={!editable}
          onClick={add.onToggleAdd}
        >
          <Plus aria-hidden /> Add skill
        </Button>
      </div>
      {add.addOpen && add.addPanel}
      {missing.items.length > 0 && (
        <ol aria-label={missing.title} className="divide-y rounded-lg border">
          {missing.items.map((s) => (
            <li
              key={s.skillId}
              className="grid grid-cols-[1.5rem_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-0.5 px-3 py-2 sm:grid-cols-[1.5rem_minmax(0,1fr)_6.5rem_3rem_11rem_auto]"
            >
              <span aria-hidden className="font-mono text-xs text-muted-foreground">
                {s.rank}
              </span>
              <span className="text-sm font-medium break-words">{s.name}</span>
              <span className="col-start-2 font-mono text-xs text-muted-foreground sm:col-start-auto">
                {s.level}
                <span className="sm:hidden">
                  {" "}
                  · {s.hours} · {s.origin}
                </span>
              </span>
              <span className="hidden font-mono text-xs text-muted-foreground sm:block">
                {s.hours}
              </span>
              <span className="hidden truncate text-xs text-muted-foreground sm:block">
                {s.origin}
              </span>
              <Button
                size="icon-sm"
                variant="ghost"
                className="col-start-3 row-span-2 row-start-1 text-muted-foreground hover:text-destructive sm:col-start-auto sm:row-span-1"
                aria-label={`Remove ${s.name}`}
                title={`Remove ${s.name}`}
                disabled={!editable || change.isPending}
                onClick={() => remove(s.skillId)}
              >
                <X aria-hidden />
              </Button>
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}
