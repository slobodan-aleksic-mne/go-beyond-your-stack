import { LinkedSkillChips } from "@/components/LinkedSkillChips";
import { Checkbox } from "@/components/ui/checkbox";
import { cn } from "@/lib/utils";
import type { LinkedSkill } from "@/types";

type CvItemRowProps = {
  id: string;
  title: string;
  meta: string;
  skills: LinkedSkill[];
  onProfile: boolean;
  selected: boolean;
  onToggle: (selected: boolean) => void;
};

/** A role or project the CV shows, with the skills it links; one already saved stays unticked. */
export function CvItemRow({
  id,
  title,
  meta,
  skills,
  onProfile,
  selected,
  onToggle,
}: CvItemRowProps) {
  const box = `cv-item-${id}`;
  return (
    <li className={cn("flex items-start gap-3 px-3 py-2.5", onProfile && "opacity-60")}>
      <Checkbox
        id={box}
        className="mt-0.5"
        checked={selected}
        disabled={onProfile}
        onCheckedChange={(v) => onToggle(v === true)}
      />
      <div className="min-w-0 flex-1 space-y-1">
        <label htmlFor={box} className="block">
          <span className="text-sm font-medium">{title}</span>
          <span className="block text-xs text-muted-foreground">
            {meta}
            {onProfile && " · already on your profile"}
          </span>
        </label>
        <LinkedSkillChips skills={skills} label={`Skills used in ${title}`} />
      </div>
    </li>
  );
}
