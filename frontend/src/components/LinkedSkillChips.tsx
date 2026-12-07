import { GraduationCap } from "lucide-react";

import { cn } from "@/lib/utils";
import type { LinkedSkill } from "@/types";

/** Skills linked to a role or project: solid when on the profile, dashed when not (yet). */
export function LinkedSkillChips({ skills, label }: { skills: LinkedSkill[]; label: string }) {
  if (skills.length === 0) return null;
  return (
    <ul aria-label={label} className="flex flex-wrap gap-1">
      {skills.map((s) => (
        <li
          key={s.skillId}
          title={s.learned?.hint ?? (s.onProfile ? "On your profile" : "Not on your profile")}
          className={cn(
            "inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 font-mono text-[11px]",
            s.learned
              ? "bg-success-soft text-success"
              : s.onProfile
                ? "bg-primary-soft text-accent-foreground"
                : "border border-dashed text-muted-foreground",
          )}
        >
          {s.learned && <GraduationCap aria-hidden className="size-3" />}
          {s.name}
          {s.learned && <span className="sr-only"> ({s.learned.label})</span>}
          {!s.onProfile && <span className="sr-only"> (not on your profile)</span>}
        </li>
      ))}
    </ul>
  );
}
