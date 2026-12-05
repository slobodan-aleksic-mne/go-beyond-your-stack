import { Plus } from "lucide-react";
import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import type { UserSkill } from "@/types";

import { useSkillSearch, useUpsertUserSkill } from "../api";

type SkillSearchProps = { userId: string; skills: UserSkill[] };

export function SkillSearch({ userId, skills }: SkillSearchProps) {
  const [query, setQuery] = useState("");
  const results = useSkillSearch(query);
  const upsert = useUpsertUserSkill(userId);
  const owned = new Set(skills.map((s) => s.skillId));

  return (
    <div className="space-y-3">
      <div className="space-y-1.5">
        <Label htmlFor="skill-search">Add a skill</Label>
        <Input
          id="skill-search"
          type="search"
          placeholder="Search skills, for example Docker"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          maxLength={80}
        />
      </div>
      {results.isFetching && <p className="text-sm text-muted-foreground">Searching…</p>}
      {results.error && <p className="text-sm text-destructive">{results.error.message}</p>}
      {results.data?.length === 0 && (
        <p className="text-sm text-muted-foreground">No skills match “{query}”.</p>
      )}
      {results.data && results.data.length > 0 && (
        <ul className="divide-y rounded-lg border bg-card" aria-label="Search results">
          {results.data.map((skill) => (
            <li key={skill.id} className="flex items-center justify-between gap-3 px-3 py-2">
              <span>{skill.name}</span>
              {owned.has(skill.id) ? (
                <span className="text-sm text-muted-foreground">In your profile</span>
              ) : (
                <Button
                  size="sm"
                  variant="outline"
                  disabled={upsert.isPending}
                  onClick={() =>
                    upsert.mutate(
                      { skillId: skill.id, level: 1, years: 0 },
                      {
                        onSuccess: () =>
                          toast.success(`${skill.name} added. Set your level in the table.`),
                        onError: (error) =>
                          toast.error(`${skill.name} not added: ${error.message}`),
                      },
                    )
                  }
                >
                  <Plus aria-hidden />
                  Add {skill.name}
                </Button>
              )}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
