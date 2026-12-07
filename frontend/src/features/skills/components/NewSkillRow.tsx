import { LevelPicker } from "@/components/LevelPicker";
import { Input } from "@/components/ui/input";

type NewSkillRowProps = {
  name: string;
  /** "Language", "Framework", or "Custom skill · saved to your graph". */
  note: string;
  years: string;
  level: number;
  /** Level words 1–5 from the API, e.g. Basics … Expert. */
  words: string[];
  invalid?: boolean;
  autoFocus?: boolean;
  onYears: (years: string) => void;
  onLevel: (level: number) => void;
};

/** One skill in the add form: name, years and a level 1–5. */
export function NewSkillRow(props: NewSkillRowProps) {
  const { name, note, years, level, words, invalid, autoFocus, onYears, onLevel } = props;
  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
      <p className="min-w-0 flex-1 basis-36">
        <span className="block font-mono text-sm font-medium break-words">{name}</span>
        <span className="text-[11px] text-muted-foreground">{note}</span>
      </p>
      <label className="flex items-center gap-1.5 text-xs text-muted-foreground">
        <Input
          type="number"
          inputMode="numeric"
          min={0}
          max={60}
          autoFocus={autoFocus}
          value={years}
          aria-invalid={invalid}
          aria-label={`Years with ${name}`}
          className="h-8 w-16 px-2 text-center font-mono text-xs"
          onChange={(e) => onYears(e.target.value)}
        />
        years
      </label>
      <div className="flex items-center gap-2">
        <LevelPicker label={`${name} level`} value={level} onChange={onLevel} />
        <span className="w-12 text-xs text-muted-foreground">{words[level - 1]}</span>
      </div>
    </div>
  );
}
