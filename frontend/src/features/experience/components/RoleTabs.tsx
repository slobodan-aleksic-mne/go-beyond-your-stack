import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import type { FieldErrors, SkillLink } from "@/types";

import type { ProjectDraft } from "./projectDraft";
import { RoleFields, type RoleDraft } from "./RoleFields";
import { RoleProjectList } from "./RoleProjectList";
import { SkillLinkField } from "./SkillLinkField";

export type RoleTab = "role" | "projects";

/** Which tab a 422's field errors point at, so the dialog can open it. */
export const tabOf = (errors: FieldErrors): RoleTab | null => {
  const keys = Object.keys(errors);
  if (keys.some((k) => !k.startsWith("projects"))) return "role";
  return keys.length ? "projects" : null;
};

type RoleTabsProps = {
  tab: RoleTab;
  onTab: (tab: RoleTab) => void;
  role: RoleDraft;
  skills: SkillLink[];
  projects: ProjectDraft[];
  errors: FieldErrors;
  onRole: (role: RoleDraft) => void;
  onSkills: (skills: SkillLink[]) => void;
  onProjects: (projects: ProjectDraft[]) => void;
};

/** The role dialog's body: the role and its skills on one tab, its projects on the other. */
export function RoleTabs({ tab, onTab, role, skills, projects, errors, ...on }: RoleTabsProps) {
  const keys = Object.keys(errors);
  const flagged = (t: RoleTab) =>
    keys.some((k) => (t === "projects") === k.startsWith("projects")) && (
      <span aria-label="has errors" className="size-1.5 rounded-full bg-danger" />
    );
  return (
    <Tabs
      value={tab}
      onValueChange={(v) => onTab(v as RoleTab)}
      className="flex min-h-0 flex-col gap-4"
    >
      <TabsList className="w-full">
        <TabsTrigger value="role">
          Role & skills · {skills.length} {flagged("role")}
        </TabsTrigger>
        <TabsTrigger value="projects">
          Projects · {projects.length} {flagged("projects")}
        </TabsTrigger>
      </TabsList>
      <div className="-mx-1 min-h-0 overflow-y-auto px-1 pb-1">
        <TabsContent value="role" className="space-y-5">
          <RoleFields value={role} errors={errors} onChange={on.onRole} />
          <SkillLinkField
            label="Skills used in this role"
            placeholder="Link a skill, e.g. Django"
            value={skills}
            error={errors.skills}
            onChange={on.onSkills}
          />
        </TabsContent>
        <TabsContent value="projects">
          <RoleProjectList projects={projects} errors={errors} onChange={on.onProjects} />
        </TabsContent>
      </div>
    </Tabs>
  );
}
