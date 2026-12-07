import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

type StepNameProps = {
  value: string;
  error?: string;
  onChange: (name: string) => void;
  onContinue: () => void;
};

/** Step 1: the name, rendered as text everywhere; the API validates it (required, up to 60). */
export function StepName({ value, error, onChange, onContinue }: StepNameProps) {
  return (
    <form
      className="space-y-3"
      onSubmit={(e) => {
        e.preventDefault();
        onContinue();
      }}
    >
      <div className="max-w-sm space-y-1.5">
        <Label htmlFor="wizard-name">Your name</Label>
        <Input
          id="wizard-name"
          value={value}
          maxLength={80}
          autoComplete="given-name"
          aria-invalid={!!error}
          aria-describedby={error ? "wizard-name-error" : undefined}
          onChange={(e) => onChange(e.target.value)}
        />
        {error && (
          <p id="wizard-name-error" className="text-xs text-danger">
            {error}
          </p>
        )}
      </div>
      <Button type="submit" size="sm">
        Continue
      </Button>
    </form>
  );
}
