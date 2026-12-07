import type { ExperienceStack } from "@/types";

import { ExperienceGroup } from "./ExperienceGroup";
import { ExperienceItem } from "./ExperienceItem";

type StacksLearnedProps = { stacks: ExperienceStack[]; onAddStack: () => void };

/** Stack goals whose path is finished, with the skills it taught. Filled in by the app; the next
 * stack is added by choosing it as the new goal. */
export function StacksLearned({ stacks, onAddStack }: StacksLearnedProps) {
  return (
    <ExperienceGroup
      title="Stacks learned"
      note="Added when you finish a stack's learning path."
      add={{ label: "Add new stack", onClick: onAddStack }}
    >
      <ul aria-label="Stacks learned" className="space-y-2">
        {stacks.map((s) => (
          <ExperienceItem
            key={s.id}
            title={s.name}
            meta={s.period}
            skills={s.skills}
            learning={s.learning}
          />
        ))}
      </ul>
    </ExperienceGroup>
  );
}
