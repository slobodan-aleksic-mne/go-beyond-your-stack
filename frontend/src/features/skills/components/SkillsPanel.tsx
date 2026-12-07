import { Plus } from "lucide-react";
import { useState } from "react";

import { ErrorState } from "@/components/ErrorState";
import { LoadingState } from "@/components/LoadingState";
import { SkillSearchBox } from "@/components/SkillSearchBox";
import { Segmented } from "@/components/Segmented";
import { skillKey } from "@/lib/skillKey";
import type { SkillFilter, SkillOption, SkillSort } from "@/types";

import { useProfileSkillSearch, useUserSkills } from "../api";
import { NewSkillForm } from "./NewSkillForm";
import { SkillRow } from "./SkillRow";

/** Skills grouped by category, with a filter and a sort, one search to add skills and quick-add chips. */
export function SkillsPanel({ userId }: { userId: string }) {
  const [filter, setFilter] = useState<SkillFilter>("all");
  const [sort, setSort] = useState<SkillSort>("recent");
  const { data, error, isPending, refetch } = useUserSkills(userId, filter, sort);
  const [query, setQuery] = useState("");
  const search = useProfileSkillSearch(query);
  // The skill picked from search or quick add, waiting for its years and level.
  const [picked, setPicked] = useState<SkillOption | null>(null);
  if (isPending) return <LoadingState label="Loading your skills" />;
  if (error) return <ErrorState error={error} onRetry={() => refetch()} />;
  return (
    <section aria-labelledby="skills-title" className="space-y-4">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h2 id="skills-title" className="text-base font-semibold">
            Skills
          </h2>
          <p className="text-sm text-muted-foreground">
            Click a bar to change a level. Changes save at once and update your gap.
          </p>
        </div>
        <div className="flex w-full flex-wrap items-center justify-between gap-2">
          <Segmented label="Show" options={data.filters} value={filter} onChange={setFilter} />
          <Segmented label="Sort" options={data.sorts} value={sort} onChange={setSort} />
        </div>
      </div>
      <div className="space-y-3 rounded-xl border bg-card p-4">
        <SkillSearchBox
          placeholder="Add a skill: search the graph or name a custom skill"
          results={search.data}
          onQuery={setQuery}
          onPick={setPicked}
        />
        {picked && (
          <NewSkillForm
            key={skillKey(picked)}
            userId={userId}
            skill={picked}
            words={data.levelWords}
            onDone={() => setPicked(null)}
          />
        )}
        {data.quickAdd.skills.length > 0 && (
          <div className="flex flex-wrap items-center gap-2 text-[11px] text-muted-foreground">
            <span>{data.quickAdd.label}</span>
            {data.quickAdd.skills.map((s) => (
              <button
                key={s.skillId}
                type="button"
                aria-pressed={picked?.skillId === s.skillId}
                onClick={() => setPicked(s)}
                className="inline-flex items-center gap-1 rounded-full border px-2 py-0.5 font-mono text-foreground hover:bg-surface-low focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none aria-pressed:border-primary aria-pressed:bg-primary-soft"
              >
                <Plus aria-hidden className="size-3" />
                <span className="sr-only">Add </span>
                {s.name}
              </button>
            ))}
          </div>
        )}
      </div>
      {data.groups.length === 0 && (
        <p className="text-sm text-muted-foreground">No skills here yet.</p>
      )}
      {data.groups.map((g) => (
        <div key={g.id} className="space-y-1.5">
          <p className="flex items-baseline justify-between px-1 text-xs">
            <span className="font-medium">{g.title}</span>
            <span className="font-mono text-[11px] text-muted-foreground">{g.meta}</span>
          </p>
          <ul aria-label={g.title} className="divide-y rounded-xl border bg-card">
            {g.skills.map((s) => (
              <SkillRow key={s.skillId} userId={userId} skill={s} words={data.levelWords} />
            ))}
          </ul>
        </div>
      ))}
    </section>
  );
}
