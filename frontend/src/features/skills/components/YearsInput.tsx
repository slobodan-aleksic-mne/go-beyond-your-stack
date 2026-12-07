import { useState } from "react";

import { Input } from "@/components/ui/input";

type YearsInputProps = {
  name: string;
  years: number | null;
  disabled: boolean;
  onSave: (years: number) => void;
};

/** Years for a skill no role or project covers: saved on blur or Enter; the API validates 0–60. */
export function YearsInput({ name, years, disabled, onSave }: YearsInputProps) {
  const [value, setValue] = useState(years === null ? "" : String(years));
  const commit = () => {
    const next = value === "" ? Number.NaN : Number(value);
    if (next !== years) onSave(next);
  };
  return (
    <label className="flex items-center gap-1.5 text-[11px] text-muted-foreground">
      <Input
        type="number"
        inputMode="numeric"
        min={0}
        max={60}
        value={value}
        disabled={disabled}
        aria-label={`Years of ${name}`}
        className="h-7 w-14 px-2 text-xs"
        onChange={(e) => setValue(e.target.value)}
        onBlur={commit}
        onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
      />
      yrs
    </label>
  );
}
