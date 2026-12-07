import { cn } from "@/lib/utils";

type LevelStepsProps = {
  name: string;
  level: number;
  words: string[];
  disabled: boolean;
  onPick: (level: number) => void;
};

/** Five clickable segments and the level's word (Basics … Expert, from the API). */
export function LevelSteps({ name, level, words, disabled, onPick }: LevelStepsProps) {
  return (
    <span className="inline-flex items-center gap-3">
      <span role="group" aria-label={`${name} level`} className="flex gap-1">
        {[1, 2, 3, 4, 5].map((n) => (
          <button
            key={n}
            type="button"
            disabled={disabled}
            aria-pressed={n === level}
            aria-label={`Set ${name} to level ${n}, ${words[n - 1] ?? ""}`}
            onClick={() => n !== level && onPick(n)}
            className="group py-2 focus-visible:outline-none"
          >
            <span
              className={cn(
                "block h-1.5 w-5 rounded-full transition-colors group-hover:bg-primary/70 group-focus-visible:ring-2 group-focus-visible:ring-ring",
                n <= level ? "bg-primary" : "bg-border",
              )}
            />
          </button>
        ))}
      </span>
      <span className="w-14 text-xs text-muted-foreground">{words[level - 1]}</span>
    </span>
  );
}
