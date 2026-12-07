import { useEffect } from "react";

import { API } from "@/api/client";
import { useHomeStackCard } from "@/api/useHomeStackCard";
import { HomeStackCardView } from "@/components/HomeStackCardView";
import { SearchSelect } from "@/components/SearchSelect";
import { Button } from "@/components/ui/button";
import type { DraftSkill, FieldErrors } from "@/types";

import { DraftSkillRow } from "./DraftSkillRow";

type StepHomeStackProps = {
  value: string;
  /** The draft's skills: the home stack's own skills are edited here with years and level. */
  skills: DraftSkill[];
  skillErrors: FieldErrors;
  onSkills: (skills: DraftSkill[]) => void;
  error?: string;
  onChange: (s: string) => void;
  onContinue: () => void;
};

/** Step 2 (optional): the language you know best, the framework under it if you have one, and
 * your years and level for each. */
export function StepHomeStack(props: StepHomeStackProps) {
  const { value, skills, skillErrors, onSkills, error, onChange, onContinue } = props;
  const card = useHomeStackCard(value);
  // The chosen home stack's skills join the draft with the API's starting years and level.
  useEffect(() => {
    const missing = (card.data?.skills ?? []).filter(
      (s) => !skills.some((x) => x.skillId === s.skillId),
    );
    if (missing.length) onSkills([...skills, ...missing]);
  }, [card.data, skills, onSkills]);
  const row = (s: DraftSkill): DraftSkill => skills.find((x) => x.skillId === s.skillId) ?? s;
  const save = (next: DraftSkill) =>
    onSkills(
      skills.some((x) => x.skillId === next.skillId)
        ? skills.map((x) => (x.skillId === next.skillId ? next : x))
        : [...skills, next],
    );
  return (
    <div className="space-y-3">
      <p className="text-xs text-muted-foreground">
        Pick a language, or a framework under it (search "Django" for Python / Django). Every goal
        is measured from the language.
      </p>
      <div className="flex items-center gap-2">
        <div className="min-w-0 flex-1">
          <SearchSelect
            id="onboarding-home-stack"
            name="Home stack"
            url={`${API}/home-stacks`}
            value={value}
            selectedLabel={value || undefined}
            placeholder="Search a language or framework"
            rich
            invalid={!!error}
            onChange={onChange}
          />
        </div>
        {value && (
          <Button type="button" size="sm" variant="ghost" onClick={() => onChange("")}>
            Clear
          </Button>
        )}
      </div>
      <HomeStackCardView
        stack={value}
        skills={(own) => (
          <div className="space-y-1 pt-1.5">
            <p className="text-xs text-muted-foreground">
              How many years, and what level (1 basics to 5 expert)? They join your skills.
            </p>
            <ul className="divide-y rounded-md border bg-card">
              {own.map((s) => (
                <DraftSkillRow
                  key={s.skillId}
                  skill={row(s)}
                  error={skillErrors[`years:${s.skillId}`]}
                  onChange={save}
                />
              ))}
            </ul>
          </div>
        )}
      />
      {error && <p className="text-xs text-danger">{error}</p>}
      <Button size="sm" onClick={onContinue}>
        {value ? "Continue" : "Skip for now"}
      </Button>
    </div>
  );
}
