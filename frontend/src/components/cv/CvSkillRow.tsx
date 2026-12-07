import { LevelPicker } from "@/components/LevelPicker";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { cn } from "@/lib/utils";
import type { CvSkill } from "@/types";

export type SkillPick = { selected: boolean; level: number; years: number };

type CvSkillRowProps = { skill: CvSkill; pick: SkillPick; onChange: (pick: SkillPick) => void };

const MATCH = { alias: "Alias match", graph: "Skill graph", custom: "Custom skill" };

/** One skill the CV shows: tick it, adjust level and years; the evidence says where it was found. */
export function CvSkillRow({ skill, pick, onChange }: CvSkillRowProps) {
  const id = `cv-skill-${skill.skillId}`;
  const same = skill.status === "on_profile";
  return (
    <li
      className={cn("flex flex-wrap items-start gap-x-3 gap-y-2 px-3 py-2.5", same && "opacity-60")}
    >
      <Checkbox
        id={id}
        className="mt-0.5"
        checked={pick.selected}
        disabled={same}
        onCheckedChange={(v) => onChange({ ...pick, selected: v === true })}
      />
      <div className="min-w-0 flex-1 basis-40 space-y-0.5">
        <label htmlFor={id} className="flex flex-wrap items-center gap-1.5">
          <span className="font-mono text-xs font-medium">{skill.name}</span>
          <span className="text-[10px] tracking-wide text-muted-foreground uppercase">
            {MATCH[skill.match]}
          </span>
          {skill.status === "new" && (
            <span className="rounded-full bg-success-soft px-1.5 text-[10px] font-medium text-success">
              New
            </span>
          )}
        </label>
        <p className="text-xs text-muted-foreground">{skill.evidence}</p>
        {skill.note && <p className="text-xs text-brand">{skill.note}</p>}
      </div>
      {!same && (
        <div className={cn("flex items-center gap-3", !pick.selected && "opacity-50")}>
          <span className="flex items-center gap-1.5">
            <Input
              type="number"
              inputMode="numeric"
              min={0}
              max={60}
              value={pick.years}
              disabled={!pick.selected}
              aria-label={`Years with ${skill.name}`}
              className="h-7 w-14 px-2 text-center font-mono text-xs"
              onChange={(e) => onChange({ ...pick, years: Number(e.target.value) })}
            />
            <span className="text-xs text-muted-foreground">yrs</span>
          </span>
          <LevelPicker
            label={`${skill.name} level`}
            value={pick.level}
            onChange={(level) => pick.selected && onChange({ ...pick, level })}
          />
        </div>
      )}
    </li>
  );
}
