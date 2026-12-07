import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";

type ProjectGoalFieldProps = {
  id: string;
  value: string;
  examples: string[];
  onChange: (description: string) => void;
};

/** The project goal: a description first; the API's examples fill the box in one click. */
export function ProjectGoalField({ id, value, examples, onChange }: ProjectGoalFieldProps) {
  return (
    <div className="space-y-2">
      <Label htmlFor={id}>What do you want to build?</Label>
      <Textarea
        id={id}
        rows={3}
        maxLength={2000}
        placeholder="Describe the project in a sentence or two"
        value={value}
        onChange={(e) => onChange(e.target.value)}
      />
      {examples.length > 0 && (
        <div className="space-y-1.5">
          <p className="text-xs text-muted-foreground">Or start from an example:</p>
          <ul className="flex flex-wrap gap-1.5">
            {examples.map((text) => (
              <li key={text}>
                <button
                  type="button"
                  aria-pressed={value === text}
                  onClick={() => onChange(text)}
                  className="rounded-full border border-dashed px-2.5 py-1 text-left text-xs text-muted-foreground hover:border-primary hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none aria-pressed:border-solid aria-pressed:border-primary aria-pressed:bg-primary-soft aria-pressed:text-foreground"
                >
                  {text}
                </button>
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}
