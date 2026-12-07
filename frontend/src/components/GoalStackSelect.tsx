import { API, query } from "@/api/client";
import { SearchSelect } from "@/components/SearchSelect";
import type { StackOption } from "@/types";

type GoalStackSelectProps = {
  id: string;
  homeStack: string;
  /** The API's goal stacks, for the chosen one's card. */
  stacks: StackOption[];
  value: string;
  onChange: (stackId: string) => void;
};

/** A goal stack from the API's searchable list (a language, or a framework under it), then the
 * chosen one's card with its distance, head start and skills. */
export function GoalStackSelect({ id, homeStack, stacks, value, onChange }: GoalStackSelectProps) {
  const stack = stacks.find((s) => s.value === value);
  return (
    <>
      <SearchSelect
        id={id}
        name="Goal stack"
        url={`${API}/goal-stacks${query({ home: homeStack || undefined })}`}
        value={value}
        selectedLabel={stack?.label}
        placeholder="Search a language or framework, e.g. Rust or Axum"
        onChange={onChange}
      />
      {stack && (
        <div className="space-y-1 rounded-lg border border-primary bg-primary-soft/60 px-3.5 py-3">
          <p className="flex flex-wrap items-center justify-between gap-2">
            <span className="text-sm font-medium">{stack.label}</span>
            <span className="font-mono text-[11px] text-muted-foreground">{stack.hint}</span>
          </p>
          <p className="text-xs text-muted-foreground">{stack.description}</p>
          <p className="font-mono text-[11px] text-foreground/80">{stack.detail}</p>
        </div>
      )}
    </>
  );
}
