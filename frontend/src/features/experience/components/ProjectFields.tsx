import { FormField } from "@/components/FormField";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import type { FieldErrors } from "@/types";

import type { ProjectDraft } from "./projectDraft";
import { SkillLinkField } from "./SkillLinkField";
import { YearRange } from "./YearRange";

type ProjectFieldsProps = {
  /** Unique per form, for input ids. */
  id: string;
  value: ProjectDraft;
  errors: FieldErrors;
  /** Error keys for this project, e.g. "projects.0." inside a role; "" on its own. */
  at?: string;
  onChange: (project: ProjectDraft) => void;
};

/** Name, years, what it did and the skills it used; the API's 422 messages show under each field. */
export function ProjectFields({ id, value, errors, at = "", onChange }: ProjectFieldsProps) {
  const summaryError = errors[`${at}summary`];
  return (
    <div className="space-y-3">
      <FormField
        id={`${id}-name`}
        label="Project name"
        maxLength={80}
        value={value.name}
        error={errors[`${at}name`]}
        placeholder="e.g. Realtime stock alerts"
        onChange={(e) => onChange({ ...value, name: e.target.value })}
      />
      <YearRange
        id={id}
        value={value}
        fromError={errors[`${at}startYear`]}
        toError={errors[`${at}endYear`]}
        currentLabel="Still running"
        placeholder="e.g. 2022"
        onChange={(years) => onChange({ ...value, ...years })}
      />
      <div className="space-y-1.5">
        <Label htmlFor={`${id}-summary`}>What it did (optional)</Label>
        <Textarea
          id={`${id}-summary`}
          rows={2}
          maxLength={300}
          value={value.summary}
          aria-invalid={!!summaryError}
          placeholder="e.g. Pushes price changes to 3k shop owners over WebSockets."
          onChange={(e) => onChange({ ...value, summary: e.target.value })}
        />
        {summaryError && <p className="text-xs text-danger">{summaryError}</p>}
      </div>
      <SkillLinkField
        label="Skills used in this project"
        placeholder="Link a skill, e.g. Redis"
        value={value.skills}
        error={errors[`${at}skills`]}
        onChange={(skills) => onChange({ ...value, skills })}
      />
    </div>
  );
}
