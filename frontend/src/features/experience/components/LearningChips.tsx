import { Hourglass, Plus } from "lucide-react";

import type { LearningSkill } from "@/types";

type LearningChipsProps = { name: string; learning: LearningSkill[]; onLearn?: () => void };

/** Skills on the path for this role or project (dashed, green), then "+ Learn a skill". */
export function LearningChips({ name, learning, onLearn }: LearningChipsProps) {
  if (!learning.length && !onLearn) return null;
  return (
    <ul aria-label={`Learning for ${name}`} className="flex flex-wrap gap-1">
      {learning.map((s) => (
        <li
          key={s.skillId}
          title={s.hint}
          className="inline-flex items-center gap-1 rounded-md border border-dashed border-success/50 px-1.5 py-0.5 font-mono text-[11px] text-success"
        >
          <Hourglass aria-hidden className="size-3" />
          {s.name}
          <span className="sr-only"> ({s.hint})</span>
        </li>
      ))}
      {onLearn && (
        <li>
          <button
            type="button"
            onClick={onLearn}
            className="inline-flex items-center gap-1 rounded-md border border-dashed px-1.5 py-0.5 text-[11px] text-muted-foreground hover:border-primary hover:text-primary focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
          >
            <Plus aria-hidden className="size-3" />
            Learn a skill
          </button>
        </li>
      )}
    </ul>
  );
}
