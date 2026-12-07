import { FormField } from "@/components/FormField";
import type { FieldErrors } from "@/types";

import { JobTitleSelect } from "./JobTitleSelect";
import { YearRange, type YearsDraft } from "./YearRange";

/** The role as typed; its years stay text until saved. */
export type RoleDraft = YearsDraft & { title: string; company: string };
export type RoleFieldsProps = {
  value: RoleDraft;
  errors: FieldErrors;
  onChange: (role: RoleDraft) => void;
};

/** Job title from the list, an optional company, years, and "I work here now". */
export function RoleFields({ value: v, errors, onChange }: RoleFieldsProps) {
  const set = (change: Partial<RoleDraft>) => onChange({ ...v, ...change });
  return (
    <div className="space-y-3">
      <div className="grid gap-3 sm:grid-cols-2">
        <JobTitleSelect value={v.title} error={errors.title} onChange={(title) => set({ title })} />
        <FormField
          id="role-company"
          label="Company (optional)"
          maxLength={80}
          value={v.company}
          error={errors.company}
          placeholder="e.g. Shopwave"
          onChange={(e) => set({ company: e.target.value })}
        />
      </div>
      <YearRange
        id="role"
        value={v}
        fromError={errors.startYear}
        toError={errors.endYear}
        currentLabel="I work here now"
        onChange={set}
      />
    </div>
  );
}
