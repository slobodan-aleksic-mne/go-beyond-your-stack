import { useState } from "react";

import { SkillSearchBox } from "@/components/SkillSearchBox";
import { Button } from "@/components/ui/button";
import { skillKey } from "@/lib/skillKey";
import type { DraftSkill, FieldErrors, SkillOption } from "@/types";

import { useSkillSearch } from "../api";
import { DraftSkillRow } from "./DraftSkillRow";

type StepSkillsProps = {
  skills: DraftSkill[];
  quickAdd: SkillOption[];
  addedText: string;
  errors: FieldErrors;
  showErrors: boolean;
  onChange: (skills: DraftSkill[]) => void;
  onContinue: () => void;
};

/** Step 3: skills with years and levels; search the graph or quick-add common ones. */
export function StepSkills({
  skills,
  quickAdd,
  addedText,
  errors,
  showErrors,
  onChange,
  onContinue,
}: StepSkillsProps) {
  const [query, setQuery] = useState("");
  const search = useSkillSearch(
    query,
    skills.map((s) => s.skillId),
  );
  // The API's missing parents come first (PHP for Laravel), each with its own years and level.
  const add = (s: SkillOption) =>
    onChange([
      ...skills,
      ...[...(s.parents ?? []), { skillId: skillKey(s), name: s.name }].map((x) => ({
        skillId: x.skillId,
        name: x.name,
        years: 1,
        level: 3,
      })),
    ]);
  return (
    <div className="space-y-3">
      <div className="flex items-start justify-between gap-3">
        <p className="text-xs text-muted-foreground">
          Set years of experience and your level from 1 (basics) to 5 (expert).
        </p>
        <span className="shrink-0 rounded-full bg-success-soft px-2 py-0.5 text-[11px] font-medium text-success">
          {addedText}
        </span>
      </div>
      <SkillSearchBox
        placeholder="Search the skill graph, e.g. Redis, Docker, PostgreSQL"
        results={search.data}
        onQuery={setQuery}
        onPick={add}
      />
      {skills.length > 0 && (
        <ul className="divide-y rounded-lg border">
          {skills.map((s, i) => (
            <DraftSkillRow
              key={s.skillId}
              skill={s}
              error={showErrors ? errors[`years:${s.skillId}`] : undefined}
              onChange={(next) => onChange(skills.map((x, j) => (j === i ? next : x)))}
              onRemove={() => onChange(skills.filter((_, j) => j !== i))}
            />
          ))}
        </ul>
      )}
      {quickAdd.length > 0 && (
        <div className="flex flex-wrap items-center gap-1.5">
          <span className="text-xs text-muted-foreground">Quick add</span>
          {quickAdd.map((q) => (
            <button
              key={q.skillId}
              type="button"
              onClick={() => add(q)}
              className="rounded-full border px-2 py-0.5 font-mono text-[11px] hover:bg-surface-low focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
            >
              + {q.name}
            </button>
          ))}
        </div>
      )}
      {showErrors && errors.skills && <p className="text-xs text-danger">{errors.skills}</p>}
      <Button size="sm" onClick={onContinue}>
        {skills.length ? "Continue" : "Skip for now"}
      </Button>
    </div>
  );
}
