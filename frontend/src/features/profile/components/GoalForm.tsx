import { type FormEvent, useState } from "react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import type { Goal, GoalKind } from "@/types";

import { useSetGoal } from "../api";

const kindLabel: Record<GoalKind, string> = {
  stack: "Learn a new stack",
  role: "Reach a role",
  project: "Build a project",
};

type GoalFormProps = { userId: string; goal: Goal | null };

export function GoalForm({ userId, goal }: GoalFormProps) {
  const [kind, setKind] = useState<GoalKind>(goal?.kind ?? "stack");
  const [title, setTitle] = useState(goal?.title ?? "");
  const [targetStack, setTargetStack] = useState(goal?.targetStack ?? "");
  const [description, setDescription] = useState(goal?.description ?? "");
  const setGoal = useSetGoal(userId);

  function submit(event: FormEvent) {
    event.preventDefault();
    setGoal.mutate(
      {
        kind,
        title,
        targetStack: kind === "stack" ? targetStack : null,
        description: description || null,
      },
      {
        onSuccess: () => toast.success("Goal saved. Your gap and path follow the new goal."),
        onError: (error) => toast.error(`Goal not saved: ${error.message}`),
      },
    );
  }

  return (
    <form onSubmit={submit} className="space-y-4" aria-labelledby="goal-form-title">
      <h2 id="goal-form-title" className="text-lg font-semibold">
        Change your goal
      </h2>
      <div className="grid gap-4 sm:grid-cols-2">
        <div className="space-y-1.5">
          <Label htmlFor="goal-kind">Kind of goal</Label>
          <Select value={kind} onValueChange={(v) => setKind(v as GoalKind)}>
            <SelectTrigger id="goal-kind" className="w-full">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {(Object.keys(kindLabel) as GoalKind[]).map((k) => (
                <SelectItem key={k} value={k}>
                  {kindLabel[k]}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
        {kind === "stack" && (
          <div className="space-y-1.5">
            <Label htmlFor="goal-stack">Target stack</Label>
            <Input
              id="goal-stack"
              value={targetStack}
              onChange={(e) => setTargetStack(e.target.value)}
              maxLength={80}
            />
          </div>
        )}
      </div>
      <div className="space-y-1.5">
        <Label htmlFor="goal-title">Goal</Label>
        <Input
          id="goal-title"
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          maxLength={80}
        />
      </div>
      <div className="space-y-1.5">
        <Label htmlFor="goal-description">What you want to build (optional)</Label>
        <Textarea
          id="goal-description"
          value={description}
          onChange={(e) => setDescription(e.target.value)}
          maxLength={2000}
          rows={3}
        />
      </div>
      <Button type="submit" disabled={setGoal.isPending}>
        {setGoal.isPending ? "Saving goal…" : "Save goal"}
      </Button>
    </form>
  );
}
