import { cn } from "@/lib/utils";

type LevelPickerProps = {
  label: string;
  value: number;
  onChange: (level: number) => void;
  size?: "sm" | "md";
  invalid?: boolean;
};

/** Levels 1 (basics) to 5 (expert) as a radio group of five boxes; levels up to `value` fill. */
export function LevelPicker({ label, value, onChange, size = "sm", invalid }: LevelPickerProps) {
  return (
    <div
      role="radiogroup"
      aria-label={label}
      aria-invalid={invalid}
      className={cn("flex gap-1", size === "md" && "w-full gap-1.5")}
    >
      {[1, 2, 3, 4, 5].map((level) => (
        <button
          key={level}
          type="button"
          role="radio"
          aria-checked={level === value}
          aria-label={`Level ${level}`}
          tabIndex={level === value ? 0 : -1}
          onClick={() => onChange(level)}
          onKeyDown={(e) => {
            if (e.key === "ArrowRight" || e.key === "ArrowUp") onChange(Math.min(5, value + 1));
            if (e.key === "ArrowLeft" || e.key === "ArrowDown") onChange(Math.max(1, value - 1));
          }}
          className={cn(
            "rounded-sm font-mono font-medium transition-colors focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none",
            size === "sm" ? "h-6 w-6 text-[11px]" : "h-10 min-w-0 flex-1 rounded-md text-sm",
            level <= value
              ? "bg-primary text-primary-foreground"
              : "bg-surface-low text-muted-foreground hover:bg-muted",
          )}
        >
          {level}
        </button>
      ))}
    </div>
  );
}
