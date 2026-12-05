import { Trash2 } from "lucide-react";
import { useState } from "react";
import { toast } from "sonner";

import { LevelSelect } from "@/components/LevelSelect";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { TableCell, TableRow } from "@/components/ui/table";
import type { UserSkill } from "@/types";

import { useRemoveUserSkill, useUpsertUserSkill } from "../api";

type SkillRowProps = { userId: string; skill: UserSkill };

export function SkillRow({ userId, skill }: SkillRowProps) {
  const [years, setYears] = useState(String(skill.years));
  const upsert = useUpsertUserSkill(userId);
  const remove = useRemoveUserSkill(userId);

  function save(level: number, yearsValue: number) {
    upsert.mutate(
      { skillId: skill.skillId, level, years: yearsValue },
      {
        onSuccess: () => toast.success(`${skill.name} saved`),
        onError: (error) => {
          setYears(String(skill.years));
          toast.error(`${skill.name} not saved: ${error.message}`);
        },
      },
    );
  }

  return (
    <TableRow>
      <TableCell className="font-medium">{skill.name}</TableCell>
      <TableCell>
        {/* Level and years share a cell and stack on small screens, so the row fits at 390 px. */}
        <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
          <LevelSelect
            className="w-36"
            value={skill.level}
            onChange={(level) => save(level, skill.years)}
            disabled={upsert.isPending}
            aria-label={`${skill.name} level`}
          />
          <label className="flex items-center gap-1.5 text-sm text-muted-foreground">
            <Input
              type="number"
              inputMode="numeric"
              min={0}
              max={60}
              className="w-16"
              value={years}
              aria-label={`${skill.name} years of experience`}
              onChange={(e) => setYears(e.target.value)}
              onBlur={() => {
                if (years !== String(skill.years)) save(skill.level, Number(years));
              }}
            />
            years
          </label>
        </div>
      </TableCell>
      <TableCell className="text-right">
        <Button
          variant="ghost"
          size="icon"
          aria-label={`Remove ${skill.name}`}
          disabled={remove.isPending}
          onClick={() =>
            remove.mutate(skill.skillId, {
              onSuccess: () => toast.success(`${skill.name} removed`),
              onError: (error) => toast.error(`${skill.name} not removed: ${error.message}`),
            })
          }
        >
          <Trash2 aria-hidden />
        </Button>
      </TableCell>
    </TableRow>
  );
}
