import { useState } from "react";
import { toast } from "sonner";

import { ApiError } from "@/api/client";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { ExperienceRole, SkillLink } from "@/types";

import { useAddRole, useUpdateRole } from "../api";
import { draftOf, inputOf, linksOf, yearsFrom, yearsOf, type ProjectDraft } from "./projectDraft";
import type { RoleDraft } from "./RoleFields";
import { RoleTabs, tabOf, type RoleTab } from "./RoleTabs";

const emptyRole: RoleDraft = { title: "", company: "", from: "", to: "", current: false };

const roleDraftOf = (r: ExperienceRole): RoleDraft => ({
  title: r.title,
  company: r.company,
  ...yearsOf(r),
});

type RoleDialogProps = { userId: string; editing?: ExperienceRole; onClose: () => void };

/** Add or edit a role with its skills and the projects built there, in one write. */
export function RoleDialog({ userId, editing, onClose }: RoleDialogProps) {
  const [role, setRole] = useState(editing ? roleDraftOf(editing) : emptyRole);
  const [skills, setSkills] = useState<SkillLink[]>(editing ? linksOf(editing.skills) : []);
  const [projects, setProjects] = useState<ProjectDraft[]>(
    editing ? editing.projects.map(draftOf) : [],
  );
  const [tab, setTab] = useState<RoleTab>("role");
  const create = useAddRole(userId);
  const update = useUpdateRole(userId);
  const add = editing ? update : create;
  const errors = add.error instanceof ApiError ? add.error.fields : {};
  const n = projects.length;
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="flex max-h-[90vh] flex-col sm:max-w-xl">
        <form
          className="flex min-h-0 flex-col gap-4"
          onSubmit={(e) => {
            e.preventDefault();
            const fields = {
              title: role.title,
              company: role.company,
              ...yearsFrom(role),
              skills,
              projects: projects.map(inputOf),
            };
            const done = {
              onSuccess: (saved: { message: string }) => {
                toast.success(saved.message);
                onClose();
              },
              onError: (e: Error) => {
                const t = e instanceof ApiError ? tabOf(e.fields) : null;
                if (t) setTab(t);
              },
            };
            if (editing) update.mutate({ ...fields, id: editing.id }, done);
            else create.mutate(fields, done);
          }}
        >
          <DialogHeader>
            <DialogTitle>{editing ? "Edit role" : "Add a role"}</DialogTitle>
            <DialogDescription>
              {editing
                ? "Change the role, its skills, and the projects you built there."
                : "Link the skills you used, and add the projects you built there."}
            </DialogDescription>
          </DialogHeader>
          <RoleTabs
            tab={tab}
            onTab={setTab}
            role={role}
            skills={skills}
            projects={projects}
            errors={errors}
            onRole={setRole}
            onSkills={setSkills}
            onProjects={setProjects}
          />
          {add.error && (
            <p role="alert" className="text-xs text-danger">
              {add.error.message}
            </p>
          )}
          <DialogFooter>
            <Button type="button" variant="outline" onClick={onClose}>
              Cancel
            </Button>
            <Button type="submit" disabled={add.isPending}>
              {editing
                ? "Save role"
                : n
                  ? `Add role and ${n} ${n === 1 ? "project" : "projects"}`
                  : "Add role"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
