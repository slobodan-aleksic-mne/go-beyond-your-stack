import { Pencil, X } from "lucide-react";

import { LearnedBadgeView } from "@/components/LearnedBadgeView";
import { LinkedSkillChips } from "@/components/LinkedSkillChips";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";
import type { LearnedBadge, LearningSkill, LinkedSkill } from "@/types";

import { LearningChips } from "./LearningChips";

type ExperienceItemProps = {
  title: string;
  meta: string;
  current?: boolean;
  /** The API's badge for an item a finished learning path added. */
  origin?: LearnedBadge | null;
  skills: LinkedSkill[];
  learning: LearningSkill[];
  /** Absent when the item cannot learn more (a stack that is not the active goal). */
  onLearn?: () => void;
  removing?: boolean;
  /** Absent for a learned stack: it comes from the path, so it is not edited or removed. */
  onEdit?: () => void;
  onRemove?: () => void;
};

/** One role or project: title, company and years (or summary), linked skills, edit, remove. */
export function ExperienceItem({
  title,
  meta,
  current,
  origin,
  skills,
  learning,
  onLearn,
  removing,
  onEdit,
  onRemove,
}: ExperienceItemProps) {
  return (
    <li
      className={cn(
        "group space-y-1.5 rounded-lg border px-3 py-2.5",
        current ? "border-primary/40 bg-primary-soft/60" : "bg-card",
      )}
    >
      <div className="flex items-start gap-2">
        <div className="min-w-0 flex-1">
          <p className="text-sm font-medium break-words">
            {title}
            {origin && <LearnedBadgeView badge={origin} className="ml-1.5" />}
          </p>
          <p className="text-xs text-muted-foreground">
            {meta}
            {current && (
              <span className="ml-1.5 inline-block rounded-full bg-success-soft px-1.5 text-[10px] font-medium text-success">
                Current
              </span>
            )}
          </p>
        </div>
        {onEdit && (
          <Button
            size="icon-xs"
            variant="ghost"
            aria-label={`Edit ${title}`}
            onClick={onEdit}
            className="shrink-0 text-muted-foreground"
          >
            <Pencil aria-hidden />
          </Button>
        )}
        {onRemove && (
          <Button
            size="icon-xs"
            variant="ghost"
            aria-label={`Remove ${title}`}
            disabled={removing}
            onClick={onRemove}
            className="shrink-0 text-muted-foreground"
          >
            <X aria-hidden />
          </Button>
        )}
      </div>
      <LinkedSkillChips skills={skills} label={`Skills used in ${title}`} />
      <LearningChips name={title} learning={learning} onLearn={onLearn} />
    </li>
  );
}
