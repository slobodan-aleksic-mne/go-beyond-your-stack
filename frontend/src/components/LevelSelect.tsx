import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { formatLevel } from "@/lib/format";

/** The five levels the API accepts. Listing them is presentation; the API validates the value. */
const LEVELS = [1, 2, 3, 4, 5] as const;

type LevelSelectProps = {
  id?: string;
  value: number;
  onChange: (level: number) => void;
  disabled?: boolean;
  className?: string;
  "aria-label"?: string;
};

export function LevelSelect({
  id,
  value,
  onChange,
  disabled,
  className,
  ...aria
}: LevelSelectProps) {
  return (
    <Select value={String(value)} onValueChange={(v) => onChange(Number(v))} disabled={disabled}>
      <SelectTrigger id={id} className={className ?? "w-40"} aria-label={aria["aria-label"]}>
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        {LEVELS.map((level) => (
          <SelectItem key={level} value={String(level)}>
            {formatLevel(level)}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
