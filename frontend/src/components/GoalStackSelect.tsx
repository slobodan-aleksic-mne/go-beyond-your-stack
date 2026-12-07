import { API, query } from "@/api/client";
import { DistanceBadge } from "@/components/DistanceBadge";
import { GoalOptionList } from "@/components/GoalOptionList";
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
 * chosen one's card with its distance, head start and target skills. */
export function GoalStackSelect({ id, homeStack, stacks, value, onChange }: GoalStackSelectProps) {
  const stack = stacks.find((s) => s.id === value);
  return (
    <>
      <SearchSelect
        id={id}
        url={`${API}/goal-stacks${query({ home: homeStack || undefined })}`}
        value={value}
        selectedLabel={stack?.label}
        placeholder="Search a language or framework, e.g. Rust or Axum"
        onChange={onChange}
      />
      {stack && (
        <GoalOptionList
          label="Chosen stack"
          value={stack.id}
          onChange={() => undefined}
          choices={[{ ...stack, depth: 0, badge: <DistanceBadge distance={stack.distance} /> }]}
        />
      )}
    </>
  );
}
