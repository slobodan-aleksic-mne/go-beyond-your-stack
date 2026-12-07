import { GoalPicker } from "@/components/GoalPicker";
import { Button } from "@/components/ui/button";
import type { DraftGoal, GoalType, OnboardingOptions, StackOption } from "@/types";

type StepGoalProps = {
  options: OnboardingOptions;
  /** From the API's draft check, already sorted by distance. */
  stacks: StackOption[];
  /** From the API's draft check: each role with its distance and carry-over. */
  homeStack: string;
  goal: DraftGoal | null;
  type: GoalType;
  error?: string;
  onType: (t: GoalType) => void;
  onChange: (goal: DraftGoal) => void;
  onDone: () => void;
};

/** Step 4: the goal as a role, a project or a new stack (with distance from the home stack). */
export function StepGoal(props: StepGoalProps) {
  const { options, stacks, homeStack, goal, type, error, ...on } = props;
  return (
    <div className="space-y-3">
      <GoalPicker
        idPrefix="wizard"
        type={type}
        value={goal}
        stacks={stacks}
        projectExamples={options.projectExamples}
        homeStack={homeStack}
        onType={on.onType}
        onChange={on.onChange}
      />
      {error && <p className="text-xs text-danger">{error}</p>}
      <Button size="sm" onClick={on.onDone}>
        Done
      </Button>
    </div>
  );
}
