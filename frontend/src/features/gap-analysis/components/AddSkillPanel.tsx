import { useState } from "react";
import { toast } from "sonner";

import { SkillSearchBox } from "@/components/SkillSearchBox";
import type { SkillOption } from "@/types";

import { useAddGapSkill, useGapSkillSearch } from "../api";
import { CustomSkillDraftPanel } from "./CustomSkillDraftPanel";

/** 'Add skill to gap': a graph skill joins at once; a custom one gets an AI draft to review first. */
export function AddSkillPanel({ addable }: { addable: { skillId: string; name: string }[] }) {
  const [query, setQuery] = useState("");
  const [custom, setCustom] = useState<SkillOption | null>(null);
  const search = useGapSkillSearch(query);
  const add = useAddGapSkill();
  const pick = (s: SkillOption) =>
    s.custom
      ? setCustom(s)
      : add.mutate(s, {
          onSuccess: (message) => toast.success(message),
          onError: (e) => toast.error(e.message),
        });
  if (custom) return <CustomSkillDraftPanel skill={custom} onClose={() => setCustom(null)} />;
  return (
    <div className="space-y-2.5 rounded-lg border border-primary/60 bg-primary-soft/30 p-3">
      <SkillSearchBox
        placeholder="Search the skill graph or name a custom skill"
        results={search.data}
        onQuery={setQuery}
        onPick={pick}
      />
      <div className="flex flex-wrap items-center gap-2 text-[11px] text-muted-foreground">
        {addable.length > 0 && <span>From the graph:</span>}
        {addable.map((a) => (
          <button
            key={a.skillId}
            type="button"
            onClick={() => pick({ ...a, category: "From the graph" })}
            className="rounded-full border bg-card px-2 py-0.5 font-mono text-foreground hover:bg-surface-low focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
          >
            + {a.name}
          </button>
        ))}
      </div>
      <p className="text-[11px] text-muted-foreground">
        Not in the graph? Type its name, then describe it and its checklist yourself or let the AI
        draft them.
      </p>
    </div>
  );
}
