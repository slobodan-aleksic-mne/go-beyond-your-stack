import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import type { GoalType } from "@/types";

/** Role, Project or New stack, as the brief requires. */
export function GoalTypeTabs({
  value,
  onChange,
}: {
  value: GoalType;
  onChange: (t: GoalType) => void;
}) {
  return (
    <Tabs value={value} onValueChange={(v) => onChange(v as GoalType)}>
      <TabsList>
        <TabsTrigger value="role">Role</TabsTrigger>
        <TabsTrigger value="project">Project</TabsTrigger>
        <TabsTrigger value="stack">New stack</TabsTrigger>
      </TabsList>
    </Tabs>
  );
}
