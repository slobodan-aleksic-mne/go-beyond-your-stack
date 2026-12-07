import { X } from "lucide-react";

import { LevelPicker } from "@/components/LevelPicker";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { DraftSkill } from "@/types";

type DraftSkillRowProps = {
  skill: DraftSkill;
  error?: string;
  onChange: (skill: DraftSkill) => void;
  /** Absent for a home stack skill: change the home stack instead. */
  onRemove?: () => void;
};

/** One skill in the wizard: years of experience, level 1–5, remove. */
export function DraftSkillRow({ skill, error, onChange, onRemove }: DraftSkillRowProps) {
  const id = `years-${skill.skillId}`;
  return (
    <li className="flex flex-wrap items-center gap-x-3 gap-y-2 px-3 py-2">
      <span className="min-w-0 flex-1 basis-28 truncate font-mono text-xs">{skill.name}</span>
      <span className="flex items-center gap-1.5">
        <Input
          id={id}
          type="number"
          inputMode="numeric"
          min={0}
          max={60}
          value={Number.isNaN(skill.years) ? "" : skill.years}
          aria-label={`Years of experience with ${skill.name}`}
          aria-invalid={!!error}
          className="h-7 w-14 px-2 text-center font-mono text-xs"
          onChange={(e) =>
            onChange({
              ...skill,
              years: e.target.value === "" ? Number.NaN : Number(e.target.value),
            })
          }
        />
        <span className="text-xs text-muted-foreground">yrs</span>
      </span>
      <LevelPicker
        label={`${skill.name} level`}
        value={skill.level}
        onChange={(level) => onChange({ ...skill, level })}
      />
      {onRemove && (
        <Button
          size="icon-xs"
          variant="ghost"
          aria-label={`Remove ${skill.name}`}
          onClick={onRemove}
        >
          <X aria-hidden />
        </Button>
      )}
      {error && <p className="w-full text-xs text-danger">{error}</p>}
    </li>
  );
}
