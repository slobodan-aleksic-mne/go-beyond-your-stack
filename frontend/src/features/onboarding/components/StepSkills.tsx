import { FileUp } from "lucide-react";
import { useState } from "react";

import { SkillSearchBox } from "@/components/SkillSearchBox";
import { Button } from "@/components/ui/button";
import type { DraftSkill, FieldErrors, OnboardingDraft, SkillOption } from "@/types";

import { useSkillSearch } from "../api";
import { DraftCvImport } from "./DraftCvImport";
import { DraftSkillRow } from "./DraftSkillRow";

type StepSkillsProps = {
  draft: OnboardingDraft;
  onDraft: (draft: OnboardingDraft) => void;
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
  draft,
  onDraft,
  skills,
  quickAdd,
  addedText,
  errors,
  showErrors,
  onChange,
  onContinue,
}: StepSkillsProps) {
  const [query, setQuery] = useState("");
  const [importing, setImporting] = useState(false);
  const search = useSkillSearch(
    query,
    skills.map((s) => s.skillId),
  );
  const add = (s: SkillOption) =>
    onChange([...skills, { skillId: s.skillId, name: s.name, years: 1, level: 3 }]);
  return (
    <div className="space-y-3">
      <div className="flex items-start justify-between gap-3">
        <p className="text-xs text-muted-foreground">
          Add at least 3. Set years of experience and your level from 1 (basics) to 5 (expert).
        </p>
        <span className="shrink-0 rounded-full bg-success-soft px-2 py-0.5 text-[11px] font-medium text-success">
          {addedText}
        </span>
      </div>
      <button
        type="button"
        onClick={() => setImporting(true)}
        className="flex w-full items-center gap-3 rounded-lg border border-dashed border-primary/50 bg-primary-soft/50 px-3 py-2.5 text-left hover:bg-primary-soft focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
      >
        <FileUp aria-hidden className="size-4 shrink-0 text-brand" />
        <span className="min-w-0 flex-1">
          <span className="block text-sm font-medium">Import from your CV</span>
          <span className="block text-xs text-muted-foreground">
            {draft.cv
              ? `Imported ${draft.cv.fileName}. Import again to add more.`
              : "The AI suggests skills with levels and years. You review them first."}
          </span>
        </span>
      </button>
      <SkillSearchBox
        placeholder="Or search the skill graph, e.g. Celery, Redis, pytest"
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
      {importing && (
        <DraftCvImport draft={draft} onDraft={onDraft} onClose={() => setImporting(false)} />
      )}
      <Button size="sm" onClick={onContinue}>
        {skills.length ? "Continue" : "Skip for now"}
      </Button>
    </div>
  );
}
