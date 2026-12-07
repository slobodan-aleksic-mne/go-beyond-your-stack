import { Checkbox } from "@/components/ui/checkbox";
import { cn } from "@/lib/utils";

import { useChecklist, useToggleItem } from "../api";

type ExerciseChecklistProps = {
  userId: string;
  skillId: string;
  prompt: string;
  items: string[];
};

/** The exercise checklist on Progress; ticks are saved, and the API says when Mark as done unlocks. */
export function ExerciseChecklist({ userId, skillId, prompt, items }: ExerciseChecklistProps) {
  const { data } = useChecklist(userId, skillId);
  const toggle = useToggleItem(userId);
  return (
    <div className="space-y-2">
      <p className="flex justify-between text-sm font-medium">
        Exercise{" "}
        <span className="font-mono text-[11px] font-normal text-muted-foreground">
          {data?.countText}
        </span>
      </p>
      <p className="text-sm">{prompt}</p>
      <ul className="space-y-1.5">
        {items.map((item, i) => {
          const checked = data?.checked[i] ?? false;
          const id = `check-${skillId}-${i}`;
          return (
            <li key={item} className="flex items-center gap-2.5">
              <Checkbox
                id={id}
                checked={checked}
                disabled={!data || toggle.isPending}
                onCheckedChange={() => toggle.mutate({ skillId, index: i, isDone: !checked })}
              />
              <label
                htmlFor={id}
                className={cn("text-sm", checked && "text-muted-foreground line-through")}
              >
                {item}
              </label>
            </li>
          );
        })}
      </ul>
    </div>
  );
}
