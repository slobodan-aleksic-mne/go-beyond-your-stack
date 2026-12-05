import { type FormEvent, useState } from "react";
import { toast } from "sonner";

import { LevelSelect } from "@/components/LevelSelect";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

import { useAddCustomGapSkill } from "../api";

export function AddCustomSkill({ userId }: { userId: string }) {
  const [name, setName] = useState("");
  const [targetLevel, setTargetLevel] = useState(3);
  const add = useAddCustomGapSkill(userId);

  function submit(event: FormEvent) {
    event.preventDefault();
    add.mutate(
      { name, targetLevel },
      {
        onSuccess: () => {
          toast.success(`${name.trim()} added to your gap`);
          setName("");
        },
        onError: (error) => toast.error(`Skill not added: ${error.message}`),
      },
    );
  }

  return (
    <form onSubmit={submit} className="space-y-3 rounded-lg border bg-card p-4">
      <h2 className="font-semibold">Add a skill the analysis missed</h2>
      <div className="flex flex-wrap items-end gap-3">
        <div className="min-w-48 flex-1 space-y-1.5">
          <Label htmlFor="custom-skill-name">Skill name</Label>
          <Input
            id="custom-skill-name"
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="For example Absinthe"
            maxLength={80}
            required
          />
        </div>
        <div className="space-y-1.5">
          <Label htmlFor="custom-skill-level">Target level</Label>
          <LevelSelect id="custom-skill-level" value={targetLevel} onChange={setTargetLevel} />
        </div>
        <Button type="submit" disabled={add.isPending}>
          {add.isPending ? "Adding…" : "Add skill"}
        </Button>
      </div>
    </form>
  );
}
