import { PenLine, Sparkles } from "lucide-react";
import { useState } from "react";
import { toast } from "sonner";

import { ApiError } from "@/api/client";
import { FallbackBanner } from "@/components/FallbackBanner";
import { SourceBadge } from "@/components/SourceBadge";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import type { SkillOption } from "@/types";

import { useAddGapSkill, useDraftCustomSkill } from "../api";
import { ChecklistEditor } from "./ChecklistEditor";
import { CustomSkillDraftCard } from "./CustomSkillDraftCard";

type Props = { skill: SkillOption; onClose: () => void };

const fieldsOf = (e: Error | null) => (e instanceof ApiError ? e.fields : {});

/** A custom skill: a description and a checklist, written by the user or drafted by the AI. */
export function CustomSkillDraftPanel({ skill, onClose }: Props) {
  const [description, setDescription] = useState("");
  // What the user typed themselves: the note the AI drafts from, never its own earlier text.
  const [note, setNote] = useState("");
  const [checklist, setChecklist] = useState(["", ""]);
  const draft = useDraftCustomSkill();
  const add = useAddGapSkill();
  // A change answers the last 422, so its messages go until the next try.
  const edit =
    <T,>(set: (v: T) => void) =>
    (v: T) => {
      add.reset();
      set(v);
    };
  const generate = () =>
    draft.mutate(
      { name: skill.name, note },
      {
        onSuccess: (d) => {
          edit(setDescription)(d.description);
          setChecklist(d.checklist);
        },
      },
    );
  const submit = () =>
    add.mutate(
      { ...skill, draftId: draft.data?.draftId, description, checklist },
      {
        onSuccess: (message) => {
          toast.success(message);
          onClose();
        },
        onError: (e) => {
          if (!(e instanceof ApiError && e.status === 422)) toast.error(e.message);
        },
      },
    );
  const errors = { ...fieldsOf(draft.error), ...fieldsOf(add.error) };
  return (
    <section
      aria-label={`New custom skill ${skill.name}`}
      className="space-y-4 rounded-xl border bg-card p-4"
    >
      <header className="flex flex-wrap items-start gap-3">
        <span className="grid size-9 shrink-0 place-items-center rounded-md bg-primary-soft text-accent-foreground">
          <PenLine aria-hidden className="size-4" />
        </span>
        <div className="min-w-0 flex-1 space-y-1">
          <p className="text-[11px] font-medium tracking-wide text-muted-foreground uppercase">
            New custom skill
          </p>
          <div className="flex flex-wrap items-center gap-2">
            <h4 className="font-mono text-base font-semibold">{skill.name}</h4>
            {draft.data && <SourceBadge source={draft.data.source} />}
          </div>
        </div>
        {draft.data && (
          <span className="text-xs text-muted-foreground">{draft.data.effortText}</span>
        )}
      </header>
      <p className="text-sm text-muted-foreground">
        Describe it and list what “done” means, like the other steps on your path, or let the AI
        draft both. Nothing joins your gap until you add it.
      </p>
      {draft.data?.notice && (
        <FallbackBanner message={draft.data.notice} onRetry={generate} retrying={draft.isPending} />
      )}
      <div className="space-y-1.5">
        <Label htmlFor="custom-skill-description">Description</Label>
        <Textarea
          id="custom-skill-description"
          value={description}
          maxLength={2000}
          aria-invalid={!!(errors.description ?? errors.note)}
          className="bg-surface-low"
          placeholder="What it is and what you need it for, e.g. background jobs for order emails"
          onChange={(e) => {
            edit(setDescription)(e.target.value);
            setNote(e.target.value);
          }}
        />
        {(errors.description ?? errors.note) && (
          <p className="text-xs text-danger">{errors.description ?? errors.note}</p>
        )}
      </div>
      <ChecklistEditor items={checklist} error={errors.checklist} onChange={edit(setChecklist)} />
      {draft.data && <CustomSkillDraftCard draft={draft.data} />}
      <footer className="flex flex-wrap items-center gap-2 border-t pt-3">
        <Button size="sm" onClick={submit} disabled={add.isPending}>
          {add.isPending ? "Adding…" : "Add to gap"}
        </Button>
        <Button size="sm" variant="outline" onClick={generate} disabled={draft.isPending}>
          <Sparkles aria-hidden />
          {draft.isPending ? "Drafting…" : draft.data ? "Draft again" : "Draft with AI"}
        </Button>
        <Button size="sm" variant="ghost" className="ml-auto" onClick={onClose}>
          Cancel
        </Button>
      </footer>
    </section>
  );
}
