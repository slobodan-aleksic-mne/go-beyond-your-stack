import { FormField } from "@/components/FormField";
import { Checkbox } from "@/components/ui/checkbox";

/** Years as typed: they stay text until saved, so the API can say what is wrong. */
export type YearsDraft = { from: string; to: string; current: boolean };

type YearRangeProps = {
  /** Unique per form, for input ids. */
  id: string;
  value: YearsDraft;
  fromError?: string;
  toError?: string;
  /** e.g. "I work here now" for a role, "Still running" for a project. */
  currentLabel: string;
  placeholder?: string;
  onChange: (years: YearsDraft) => void;
};

/** From and to years, and a box for "still going" that empties the to year. */
export function YearRange({ id, value: v, currentLabel, placeholder, ...p }: YearRangeProps) {
  const set = (change: Partial<YearsDraft>) => p.onChange({ ...v, ...change });
  return (
    <div className="space-y-2">
      <div className="grid grid-cols-2 gap-3">
        <FormField
          id={`${id}-from`}
          label="From (year)"
          inputMode="numeric"
          value={v.from}
          error={p.fromError}
          placeholder={placeholder ?? "e.g. 2021"}
          onChange={(e) => set({ from: e.target.value })}
        />
        <FormField
          id={`${id}-to`}
          label="To (year)"
          inputMode="numeric"
          value={v.current ? "" : v.to}
          disabled={v.current}
          error={p.toError}
          placeholder={v.current ? "Present" : "e.g. 2024"}
          onChange={(e) => set({ to: e.target.value })}
        />
      </div>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox checked={v.current} onCheckedChange={(c) => set({ current: c === true })} />
        {currentLabel}
      </label>
    </div>
  );
}
