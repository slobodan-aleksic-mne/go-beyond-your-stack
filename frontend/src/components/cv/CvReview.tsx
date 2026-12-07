import { ArrowLeft } from "lucide-react";
import { useState, type ReactNode } from "react";

import { FallbackBanner } from "@/components/FallbackBanner";
import { SourceBadge } from "@/components/SourceBadge";
import { Button } from "@/components/ui/button";
import type { CvApply, CvImport } from "@/types";

import { CvItemRow } from "./CvItemRow";
import { CvSkillRow, type SkillPick } from "./CvSkillRow";

type CvReviewProps = {
  data: CvImport;
  applying: boolean;
  onApply: (apply: CvApply) => void;
  onBack: () => void;
  onRetry: () => void;
};

const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? "" : "s"}`;

function Section({ title, meta, children }: { title: string; meta: string; children: ReactNode }) {
  return (
    <section aria-label={title} className="space-y-1.5">
      <p className="flex items-baseline justify-between px-1 text-xs">
        <span className="font-medium">{title}</span>
        <span className="font-mono text-[11px] text-muted-foreground">{meta}</span>
      </p>
      <ul className="divide-y rounded-lg border bg-card">{children}</ul>
    </section>
  );
}

/** What the CV shows, ticked by default when new; the user edits levels and years, then applies. */
export function CvReview({ data, applying, onApply, onBack, onRetry }: CvReviewProps) {
  const [skills, setSkills] = useState<Record<string, SkillPick>>(() =>
    Object.fromEntries(data.skills.map((s) => [s.skillId, { ...s }])),
  );
  const [items, setItems] = useState<Record<string, boolean>>(() =>
    Object.fromEntries([...data.roles, ...data.projects].map((r) => [r.id, r.selected])),
  );
  const picked = data.skills.filter((s) => skills[s.skillId]?.selected);
  const roleIds = data.roles.filter((r) => items[r.id]).map((r) => r.id);
  const projectIds = data.projects.filter((p) => items[p.id]).map((p) => p.id);
  const parts = [
    picked.length && plural(picked.length, "skill"),
    roleIds.length && plural(roleIds.length, "role"),
    projectIds.length && plural(projectIds.length, "project"),
  ].filter(Boolean);
  const toggle = (id: string) => (v: boolean) => setItems((m) => ({ ...m, [id]: v }));
  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-2">
        <SourceBadge
          source={data.source}
          label={data.source === "fallback" ? "From skill graph · AI unavailable" : undefined}
        />
        <p className="text-xs text-muted-foreground">
          <span className="font-mono">{data.fileName}</span> · {data.summary}
        </p>
      </div>
      {data.notice && <FallbackBanner message={data.notice} onRetry={onRetry} />}
      <div className="max-h-[52vh] space-y-4 overflow-y-auto pr-1">
        <Section title="Skills" meta={`${picked.length} of ${data.skills.length} ticked`}>
          {data.skills.map((s) => (
            <CvSkillRow
              key={s.skillId}
              skill={s}
              pick={skills[s.skillId] ?? s}
              onChange={(p) => setSkills((m) => ({ ...m, [s.skillId]: p }))}
            />
          ))}
        </Section>
        {data.roles.length > 0 && (
          <Section title="Roles" meta={plural(data.roles.length, "role")}>
            {data.roles.map((r) => (
              <CvItemRow
                key={r.id}
                id={r.id}
                title={r.title}
                meta={`${r.company} · ${r.period}`}
                skills={r.skills}
                onProfile={r.status === "on_profile"}
                selected={items[r.id] ?? false}
                onToggle={toggle(r.id)}
              />
            ))}
          </Section>
        )}
        {data.projects.length > 0 && (
          <Section title="Projects" meta={plural(data.projects.length, "project")}>
            {data.projects.map((p) => (
              <CvItemRow
                key={p.id}
                id={p.id}
                title={p.name}
                meta={p.summary}
                skills={p.skills}
                onProfile={p.status === "on_profile"}
                selected={items[p.id] ?? false}
                onToggle={toggle(p.id)}
              />
            ))}
          </Section>
        )}
      </div>
      <div className="flex flex-wrap items-center justify-between gap-2 border-t pt-3">
        <Button variant="ghost" size="sm" onClick={onBack}>
          <ArrowLeft aria-hidden /> Another file
        </Button>
        <Button
          disabled={parts.length === 0 || applying}
          onClick={() =>
            onApply({
              importId: data.importId,
              fileName: data.fileName,
              skills: picked.map((s) => {
                const p = skills[s.skillId] ?? s;
                return { skillId: s.skillId, level: p.level, years: p.years };
              }),
              roleIds,
              projectIds,
            })
          }
        >
          {applying
            ? "Adding…"
            : parts.length
              ? `Add ${parts.join(", ")}`
              : "Tick something to add"}
        </Button>
      </div>
    </div>
  );
}
