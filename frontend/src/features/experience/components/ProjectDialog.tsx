import { useState } from "react";
import { toast } from "sonner";

import { ApiError, userUrl } from "@/api/client";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import { SearchSelect } from "@/components/SearchSelect";
import type { ExperienceProject, ExperienceRole } from "@/types";

import { useAddProject, useUpdateProject } from "../api";
import { draftOf, emptyProject, inputOf } from "./projectDraft";
import { ProjectFields } from "./ProjectFields";

type ProjectDialogProps = {
  userId: string;
  roles: ExperienceRole[];
  editing?: ExperienceProject;
  onClose: () => void;
};

const SIDE = "side";

/** Add or edit a project: the role it was built in (or a side project) and the skills it used. */
export function ProjectDialog({ userId, roles, editing, onClose }: ProjectDialogProps) {
  const [project, setProject] = useState(editing ? draftOf(editing) : emptyProject);
  const [roleId, setRoleId] = useState(editing ? (editing.roleId ?? SIDE) : (roles[0]?.id ?? SIDE));
  const role = roles.find((r) => r.id === roleId);
  const roleLabel =
    roleId === SIDE
      ? "A side project (no role)"
      : role && (role.company ? `${role.title} · ${role.company}` : role.title);
  const create = useAddProject(userId);
  const update = useUpdateProject(userId);
  const add = editing ? update : create;
  const errors = add.error instanceof ApiError ? add.error.fields : {};
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="flex max-h-[90vh] flex-col sm:max-w-md">
        <form
          className="flex min-h-0 flex-col gap-4"
          onSubmit={(e) => {
            e.preventDefault();
            const { id: _, ...input } = inputOf(project);
            const fields = { ...input, roleId: roleId === SIDE ? null : roleId };
            const done = {
              onSuccess: (saved: { message: string }) => {
                toast.success(saved.message);
                onClose();
              },
            };
            if (editing) update.mutate({ ...fields, id: editing.id }, done);
            else create.mutate(fields, done);
          }}
        >
          <DialogHeader>
            <DialogTitle>{editing ? "Edit project" : "Add a project"}</DialogTitle>
          </DialogHeader>
          <div className="-mx-1 min-h-0 space-y-3 overflow-y-auto px-1 pb-1">
            <div className="space-y-1.5">
              <Label htmlFor="project-role">Built in</Label>
              <SearchSelect
                id="project-role"
                url={userUrl(userId, "/experience/role-options")}
                value={roleId}
                selectedLabel={roleLabel}
                placeholder="Pick a role"
                invalid={!!errors.roleId}
                onChange={setRoleId}
              />
              {errors.roleId && <p className="text-xs text-danger">{errors.roleId}</p>}
            </div>
            <ProjectFields id="project" value={project} errors={errors} onChange={setProject} />
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={onClose}>
              Cancel
            </Button>
            <Button type="submit" disabled={add.isPending}>
              {editing ? "Save project" : "Add project"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
