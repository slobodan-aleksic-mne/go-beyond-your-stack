import { X } from "lucide-react";
import { useState } from "react";

import { LearnedBadgeView } from "@/components/LearnedBadgeView";
import { LevelPicker } from "@/components/LevelPicker";
import { SkillSearchBox } from "@/components/SkillSearchBox";
import { Button } from "@/components/ui/button";
import { skillKey } from "@/lib/skillKey";
import type { SkillLink } from "@/types";

import { useLinkSkillSearch } from "../api";

type SkillLinkFieldProps = {
  label: string;
  placeholder: string;
  value: SkillLink[];
  error?: string;
  onChange: (skills: SkillLink[]) => void;
};

/** Link skills from the graph (or custom ones), each with your level; saving adds them to the profile. */
export function SkillLinkField({
  label,
  placeholder,
  value,
  error,
  onChange,
}: SkillLinkFieldProps) {
  const [query, setQuery] = useState("");
  const search = useLinkSkillSearch(
    query,
    value.map((s) => s.skillId),
  );
  const set = (skillId: string, level: number) =>
    onChange(value.map((s) => (s.skillId === skillId ? { ...s, level } : s)));
  return (
    <div className="space-y-2">
      <div>
        <p className="text-sm font-medium">{label}</p>
        <p className="text-xs text-muted-foreground">
          Added to your skills with this level; a skill you have keeps its higher level.
        </p>
      </div>
      <SkillSearchBox
        placeholder={placeholder}
        results={search.data}
        onQuery={setQuery}
        // The API sends a child's missing parents (Django → Python): linked first, child nested.
        onPick={(s) =>
          onChange([
            ...value,
            ...(s.parents ?? []).map((p, depth) => ({ ...p, level: 3, depth })),
            {
              skillId: skillKey(s),
              name: s.name,
              level: 3,
              depth: s.parents?.length ?? 0,
              learned: s.learned,
            },
          ])
        }
      />
      {value.length > 0 && (
        <ul aria-label={label} className="divide-y rounded-lg border bg-card">
          {value.map((s) => (
            <li
              key={s.skillId}
              className="flex items-center gap-3 py-1.5 pr-1.5"
              style={{ paddingLeft: 12 + (s.depth ?? 0) * 20 }}
            >
              <span className="flex min-w-0 flex-1 items-center gap-2">
                <span className="truncate font-mono text-xs">{s.name}</span>
                {s.learned && <LearnedBadgeView badge={s.learned} />}
              </span>
              <LevelPicker
                label={`${s.name} level`}
                value={s.level}
                onChange={(level) => set(s.skillId, level)}
              />
              <Button
                type="button"
                size="icon-xs"
                variant="ghost"
                aria-label={`Unlink ${s.name}`}
                onClick={() => onChange(value.filter((x) => x.skillId !== s.skillId))}
              >
                <X aria-hidden />
              </Button>
            </li>
          ))}
        </ul>
      )}
      {error && <p className="text-xs text-danger">{error}</p>}
    </div>
  );
}
