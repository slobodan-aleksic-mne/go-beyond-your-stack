import { useState } from "react";
import { toast } from "sonner";

import { ApiError } from "@/api/client";
import { Button } from "@/components/ui/button";
import { skillKey } from "@/lib/skillKey";
import type { SkillOption } from "@/types";

import { useAddSkill } from "../api";
import { NewSkillRow } from "./NewSkillRow";

type NewSkillFormProps = {
  userId: string;
  skill: SkillOption;
  /** Level words 1–5 from the API, e.g. Basics … Expert. */
  words: string[];
  onDone: () => void;
};

type Rating = { years: string; level: number };
const START: Rating = { years: "1", level: 3 };
const num = (years: string) => (years === "" ? Number.NaN : Number(years));

/** The picked skill, before it is saved: years and a level 1–5 for it and for each parent the
 * API says is missing (Django brings Python), then add them together. */
export function NewSkillForm({ userId, skill, words, onDone }: NewSkillFormProps) {
  const parents = skill.parents ?? [];
  const chain = [...parents, skill];
  const [ratings, setRatings] = useState<Record<string, Rating>>({});
  const rate = (id: string) => ratings[id] ?? START;
  const change = (id: string, r: Partial<Rating>) =>
    setRatings((all) => ({ ...all, [id]: { ...rate(id), ...r } }));
  const add = useAddSkill(userId);
  const errors = add.error instanceof ApiError ? add.error.fields : {};
  const submit = () => {
    const { skillId, name, category, custom } = skill;
    add.mutate(
      {
        skillId,
        name,
        category,
        custom,
        level: rate(skillKey(skill)).level,
        years: num(rate(skillKey(skill)).years),
        parents: parents.map((p) => ({
          ...p,
          level: rate(p.skillId).level,
          years: num(rate(p.skillId).years),
        })),
      },
      {
        onSuccess: () => {
          toast.success(`${chain.map((s) => s.name).join(" / ")} added to your profile`);
          onDone();
        },
      },
    );
  };
  return (
    <form
      aria-label={`Add ${skill.name}`}
      className="space-y-2 rounded-lg border border-primary/40 bg-primary-soft/50 p-3"
      onSubmit={(e) => {
        e.preventDefault();
        submit();
      }}
    >
      {parents.length > 0 && (
        <p className="text-xs text-muted-foreground">
          <span className="font-medium text-foreground">
            {chain.map((s) => s.name).join(" / ")}
          </span>{" "}
          · {skill.name} builds on {parents.map((p) => p.name).join(" and ")}, so{" "}
          {parents.length === 1 ? "it is" : "they are"} added too.
        </p>
      )}
      {chain.map((s, i) => (
        <NewSkillRow
          key={skillKey(s)}
          name={s.name}
          note={s === skill && skill.custom ? "Custom skill · saved to your graph" : s.category}
          years={rate(skillKey(s)).years}
          level={rate(skillKey(s)).level}
          words={words}
          invalid={!!errors.years}
          autoFocus={i === 0}
          onYears={(years) => change(skillKey(s), { years })}
          onLevel={(level) => change(skillKey(s), { level })}
        />
      ))}
      {add.error && (
        <p role="alert" className="text-xs text-danger">
          {errors.years ?? errors.level ?? add.error.message}
        </p>
      )}
      <div className="flex justify-end gap-2">
        <Button type="button" size="sm" variant="ghost" onClick={onDone}>
          Cancel
        </Button>
        <Button type="submit" size="sm" disabled={add.isPending}>
          {add.isPending ? "Adding…" : "Add to profile"}
        </Button>
      </div>
    </form>
  );
}
