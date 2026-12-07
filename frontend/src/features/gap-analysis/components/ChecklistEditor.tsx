import { Plus, Square, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";

type ChecklistEditorProps = {
  items: string[];
  error?: string;
  onChange: (items: string[]) => void;
};

/** 2–5 checklist rows, written like the exercise checklists of the other steps. The bounds are
 * input limits for the form; the API validates the list (422). */
export function ChecklistEditor({ items, error, onChange }: ChecklistEditorProps) {
  const set = (i: number, value: string) => onChange(items.map((x, j) => (j === i ? value : x)));
  return (
    <fieldset className="space-y-2">
      <legend className="text-sm font-medium">
        Checklist <span className="font-normal text-muted-foreground">· 2–5 things to finish</span>
      </legend>
      <ul className="space-y-1.5">
        {items.map((item, i) => (
          <li key={i} className="flex items-center gap-2">
            <Square aria-hidden className="size-4 shrink-0 text-muted-foreground" />
            <Input
              value={item}
              maxLength={120}
              aria-label={`Checklist item ${i + 1}`}
              aria-invalid={!!error}
              placeholder={i === 0 ? "e.g. Set it up in the project" : "e.g. A test covers it"}
              className="h-8 bg-surface-low"
              onChange={(e) => set(i, e.target.value)}
            />
            <Button
              size="icon"
              variant="ghost"
              className="size-8 shrink-0"
              aria-label={`Remove item ${i + 1}`}
              disabled={items.length <= 2}
              onClick={() => onChange(items.filter((_, j) => j !== i))}
            >
              <X aria-hidden />
            </Button>
          </li>
        ))}
      </ul>
      {items.length < 5 && (
        <Button
          size="sm"
          variant="ghost"
          className="h-7 px-2 text-xs text-accent-foreground"
          onClick={() => onChange([...items, ""])}
        >
          <Plus aria-hidden /> Add item
        </Button>
      )}
      {error && <p className="text-xs text-danger">{error}</p>}
    </fieldset>
  );
}
