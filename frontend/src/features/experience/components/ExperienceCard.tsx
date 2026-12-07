import { FileUp } from "lucide-react";
import { useState } from "react";
import { useNavigate } from "react-router";
import { toast } from "sonner";

import { ErrorState } from "@/components/ErrorState";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";

import { useExperience, useRemoveExperience } from "../api";
import { ExperienceGroup } from "./ExperienceGroup";
import { ExperienceItem } from "./ExperienceItem";
import { ProfileCvImport } from "./ProfileCvImport";
import { ProjectDialog } from "./ProjectDialog";
import { RoleDialog } from "./RoleDialog";
import { StacksLearned } from "./StacksLearned";

/** Which dialog is open; an id means editing that role or project. */
type Open = { kind: "role" | "project"; id?: string } | { kind: "cv" } | null;

/** Roles & experience and projects built, with the skills they used; import a CV or add by hand. */
export function ExperienceCard({ userId }: { userId: string }) {
  const { data, error, isPending, refetch } = useExperience(userId);
  const remove = useRemoveExperience(userId);
  const [open, setOpen] = useState<Open>(null);
  const navigate = useNavigate();
  if (isPending)
    return (
      <Skeleton role="status" aria-label="Loading your experience" className="h-56 rounded-xl" />
    );
  if (error) return <ErrorState error={error} onRetry={() => refetch()} />;
  const drop = (kind: "role" | "project", id: string, title: string) =>
    remove.mutate({ kind, id }, { onSuccess: () => toast.success(`${title} removed`) });
  const close = () => setOpen(null);
  // "Learn a skill" is the gap's own "Add skill to gap", opened for this role or project.
  const learn = (kind: "role" | "project" | "stack", id: string) =>
    void navigate(`/gap?for=${kind}:${encodeURIComponent(id)}`);
  const empty = data.roles.length === 0 && data.projects.length === 0;
  return (
    <section aria-labelledby="experience-title" className="space-y-4 rounded-xl border bg-card p-5">
      <div className="space-y-1">
        <div className="flex items-center justify-between gap-2">
          <h2 id="experience-title" className="text-sm font-medium">
            Experience
          </h2>
          <Button size="xs" variant="outline" onClick={() => setOpen({ kind: "cv" })}>
            <FileUp aria-hidden /> Import CV
          </Button>
        </div>
        <p className="text-xs text-muted-foreground">
          {data.importNote ??
            (empty
              ? "Import your CV to fill this in and link skills to where you used them."
              : "Skills you link here are added to your profile.")}
        </p>
      </div>
      <ExperienceGroup
        title="Roles & Experience"
        add={{ label: "Add role", onClick: () => setOpen({ kind: "role" }) }}
      >
        {data.roles.length > 0 ? (
          <ul aria-label="Roles & Experience" className="space-y-2">
            {data.roles.map((r) => (
              <ExperienceItem
                key={r.id}
                title={r.title}
                meta={r.company ? `${r.company} · ${r.period}` : r.period}
                current={r.current}
                skills={r.skills}
                learning={r.learning}
                onLearn={() => learn("role", r.id)}
                removing={remove.isPending}
                onEdit={() => setOpen({ kind: "role", id: r.id })}
                onRemove={() => drop("role", r.id, r.title)}
              />
            ))}
          </ul>
        ) : (
          <p className="rounded-lg border border-dashed px-3 py-2 text-xs text-muted-foreground">
            No roles yet.
          </p>
        )}
      </ExperienceGroup>
      <div className="border-t" />
      <ExperienceGroup
        title="Projects Built"
        add={{ label: "Add project", onClick: () => setOpen({ kind: "project" }) }}
      >
        {data.projects.length > 0 ? (
          <ul aria-label="Projects Built" className="space-y-2">
            {data.projects.map((p) => (
              <ExperienceItem
                key={p.id}
                title={p.name}
                meta={[p.context, p.period, p.summary].filter(Boolean).join(" · ")}
                origin={p.origin}
                skills={p.skills}
                learning={p.learning}
                onLearn={() => learn("project", p.id)}
                removing={remove.isPending}
                onEdit={() => setOpen({ kind: "project", id: p.id })}
                onRemove={() => drop("project", p.id, p.name)}
              />
            ))}
          </ul>
        ) : (
          <p className="rounded-lg border border-dashed px-3 py-2 text-xs text-muted-foreground">
            No projects yet.
          </p>
        )}
      </ExperienceGroup>
      {data.stacks.length > 0 && (
        <>
          <div className="border-t" />
          <StacksLearned
            stacks={data.stacks}
            // A new stack is a new goal: the goal picker opens on its "New stack" tab.
            onAddStack={() => void navigate("/profile", { state: { changeGoal: "stack" } })}
          />
        </>
      )}
      {open?.kind === "role" && (
        <RoleDialog
          userId={userId}
          editing={data.roles.find((r) => r.id === open.id)}
          onClose={close}
        />
      )}
      {open?.kind === "project" && (
        <ProjectDialog
          userId={userId}
          roles={data.roles}
          editing={data.projects.find((p) => p.id === open.id)}
          onClose={close}
        />
      )}
      {open?.kind === "cv" && <ProfileCvImport userId={userId} onClose={close} />}
    </section>
  );
}
