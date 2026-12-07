import { X } from "lucide-react";
import { useState } from "react";
import { toast } from "sonner";

import { LearnedBadgeView } from "@/components/LearnedBadgeView";
import { Button } from "@/components/ui/button";
import type { SkillRowView } from "@/types";

import { useRemoveSkill, useUpdateSkill } from "../api";
import { LevelSteps } from "./LevelSteps";
import { RemoveSkillDialog } from "./RemoveSkillDialog";
import { SkillUseTags } from "./SkillUseTags";
import { YearsInput } from "./YearsInput";

type SkillRowProps = { userId: string; skill: SkillRowView; words: string[] };

/** One skill: name, years and what it carries over to, a clickable level, and remove. */
export function SkillRow({ userId, skill, words }: SkillRowProps) {
  const update = useUpdateSkill(userId);
  const remove = useRemoveSkill(userId);
  const [asking, setAsking] = useState(false);
  const removeNow = () =>
    remove.mutate(skill.skillId, {
      onSuccess: () => {
        setAsking(false);
        toast.success(`${skill.name} removed`);
      },
      onError: (e) => toast.error(e.message),
    });
  const setLevel = (level: number) => {
    const edit = { skillId: skill.skillId, years: skill.years };
    update.mutate(
      { ...edit, level },
      {
        onSuccess: () =>
          toast.success(`${skill.name} set to ${words[level - 1] ?? `level ${level}`}`, {
            // Undo re-sends the previous value; the API validates it like any edit.
            action: {
              label: "Undo",
              onClick: () => update.mutate({ ...edit, level: skill.level }),
            },
          }),
        onError: (e) => toast.error(e.message),
      },
    );
  };
  return (
    <li className="flex flex-wrap items-center gap-x-4 gap-y-1 px-4 py-2.5">
      <div className="min-w-0 flex-[1_1_12rem] space-y-0.5">
        <p className="flex flex-wrap items-center gap-2 font-mono text-xs">
          <span className="break-words">{skill.name}</span>
          {skill.learned && <LearnedBadgeView badge={skill.learned} />}
        </p>
        {skill.detail && <p className="text-[11px] text-muted-foreground">{skill.detail}</p>}
        <SkillUseTags uses={skill.usedIn} />
      </div>
      {skill.yearsEditable && (
        <YearsInput
          key={skill.years ?? "none"}
          name={skill.name}
          years={skill.years}
          disabled={update.isPending}
          onSave={(years) =>
            update.mutate(
              { skillId: skill.skillId, years, level: skill.level },
              {
                onSuccess: () => toast.success(`${skill.name}: ${years} years saved`),
                onError: (e) => toast.error(e.message),
              },
            )
          }
        />
      )}
      <LevelSteps
        name={skill.name}
        level={skill.level}
        words={words}
        disabled={update.isPending}
        onPick={setLevel}
      />
      {skill.removable ? (
        <Button
          size="icon-sm"
          variant="ghost"
          aria-label={`Remove ${skill.name}`}
          disabled={remove.isPending}
          // A skill others build on asks first: they are removed with it.
          onClick={() => (skill.removeWarning ? setAsking(true) : removeNow())}
        >
          <X aria-hidden />
        </Button>
      ) : (
        // Levels learned on the path come from finished steps and are never deleted.
        <span aria-hidden className="size-8" />
      )}
      {asking && skill.removeWarning && (
        <RemoveSkillDialog
          name={skill.name}
          warning={skill.removeWarning}
          pending={remove.isPending}
          onConfirm={removeNow}
          onClose={() => setAsking(false)}
        />
      )}
    </li>
  );
}
