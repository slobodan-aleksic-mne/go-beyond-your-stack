import { API } from "@/api/client";
import { GoalStackSelect } from "@/components/GoalStackSelect";
import { GoalTypeTabs } from "@/components/GoalTypeTabs";
import { ProjectGoalField } from "@/components/ProjectGoalField";
import { ProjectStackPicker } from "@/components/ProjectStackPicker";
import { SearchSelect } from "@/components/SearchSelect";
import type { DraftGoal, GoalType, StackOption } from "@/types";

type GoalPickerProps = {
  idPrefix: string;
  type: GoalType;
  value: DraftGoal | null;
  /** From the API, already sorted by distance from the home stack. */
  stacks: StackOption[];
  projectExamples: string[];
  homeStack: string;
  /** The signed-in user; none in the onboarding wizard. */
  userId?: string;
  onType: (t: GoalType) => void;
  onChange: (goal: DraftGoal) => void;
};

/** Goal type tabs, then what that type needs: a role and its stack, a project box, or a stack. */
export function GoalPicker(props: GoalPickerProps) {
  const { idPrefix, type, value, stacks, projectExamples, homeStack, userId, onType, onChange } =
    props;
  const project = value?.type === "project" ? value : null;
  const role = value?.type === "role" ? value : null;
  return (
    <div className="space-y-3">
      <GoalTypeTabs value={type} onChange={onType} />
      {type === "stack" && (
        <>
          <p className="text-xs text-muted-foreground">
            {homeStack
              ? `Sorted by distance from ${homeStack} (the challenge's stack tiers). `
              : "No home stack yet, so there is no distance to show. "}
            Pick a language on its own, or a framework under it. The head start is the share your
            skills already cover.
          </p>
          <GoalStackSelect
            id={`${idPrefix}-stack`}
            homeStack={homeStack}
            stacks={stacks}
            value={value?.type === "stack" ? value.stackId : ""}
            onChange={(stackId) => onChange({ type: "stack", stackId })}
          />
        </>
      )}
      {type === "role" && (
        <>
          <p className="text-xs text-muted-foreground">
            Pick the role you want, then the stack to do it in: a language on its own, or a
            framework under it. The role adds a few skills of its own.
          </p>
          <SearchSelect
            id={`${idPrefix}-role`}
            url={`${API}/goal-roles`}
            value={role?.roleId ?? ""}
            selectedLabel={role?.roleId || undefined}
            placeholder="Search a role, e.g. Backend Engineer"
            onChange={(roleId) => onChange({ type: "role", roleId, stackId: role?.stackId })}
          />
          <GoalStackSelect
            id={`${idPrefix}-role-stack`}
            homeStack={homeStack}
            stacks={stacks}
            value={role?.stackId ?? ""}
            onChange={(stackId) => onChange({ type: "role", roleId: role?.roleId ?? "", stackId })}
          />
        </>
      )}
      {type === "project" && (
        <>
          <ProjectGoalField
            id={`${idPrefix}-project`}
            value={project?.description ?? ""}
            examples={projectExamples}
            onChange={(description) => onChange({ ...project, type: "project", description })}
          />
          <ProjectStackPicker
            description={project?.description ?? ""}
            homeStack={homeStack}
            userId={userId}
            value={project?.stackId}
            onChange={(stackId) =>
              onChange({ type: "project", description: project?.description ?? "", stackId })
            }
          />
        </>
      )}
    </div>
  );
}
