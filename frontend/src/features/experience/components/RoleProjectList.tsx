import { Plus, Trash2 } from "lucide-react";

import { Button } from "@/components/ui/button";
import type { FieldErrors } from "@/types";

import { emptyProject, type ProjectDraft } from "./projectDraft";
import { ProjectFields } from "./ProjectFields";

type RoleProjectListProps = {
  projects: ProjectDraft[];
  errors: FieldErrors;
  onChange: (projects: ProjectDraft[]) => void;
};

/** The projects built in a role: none, one or more, each with the skills it used. */
export function RoleProjectList({ projects, errors, onChange }: RoleProjectListProps) {
  const set = (i: number, p: ProjectDraft) => onChange(projects.map((x, j) => (j === i ? p : x)));
  return (
    <div className="space-y-2">
      <div className="flex items-center justify-between gap-2">
        <p className="text-sm font-medium">Projects in this role</p>
        <Button
          type="button"
          size="xs"
          variant="ghost"
          className="text-brand"
          onClick={() => onChange([...projects, emptyProject])}
        >
          <Plus aria-hidden /> Add a project
        </Button>
      </div>
      {projects.length === 0 && (
        <p className="rounded-lg border border-dashed px-3 py-2 text-xs text-muted-foreground">
          Optional. Projects show where you used each skill.
        </p>
      )}
      <ol className="space-y-2">
        {projects.map((p, i) => (
          <li
            key={p.id ?? `new-${i}`}
            className="space-y-3 rounded-lg border bg-surface-low/60 p-3"
          >
            <div className="flex items-center justify-between gap-2">
              <span className="font-mono text-[11px] text-muted-foreground">
                Project {i + 1}
                {!p.id && " · new"}
              </span>
              <Button
                type="button"
                size="icon-xs"
                variant="ghost"
                aria-label={`Remove project ${i + 1}`}
                onClick={() => onChange(projects.filter((_, j) => j !== i))}
              >
                <Trash2 aria-hidden />
              </Button>
            </div>
            <ProjectFields
              id={`role-project-${i}`}
              value={p}
              errors={errors}
              at={`projects.${i}.`}
              onChange={(next) => set(i, next)}
            />
          </li>
        ))}
      </ol>
      {errors.projects && <p className="text-xs text-danger">{errors.projects}</p>}
    </div>
  );
}
