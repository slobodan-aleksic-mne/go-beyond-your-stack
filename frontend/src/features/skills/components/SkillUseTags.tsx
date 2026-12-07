import { BriefcaseBusiness, FolderKanban } from "lucide-react";

import type { SkillUse } from "@/types";

type SkillUseTagsProps = { uses: SkillUse[] };

/** One tag per role or project the skill was used in, as the API lists them. */
export function SkillUseTags({ uses }: SkillUseTagsProps) {
  if (!uses.length) return null;
  return (
    <ul aria-label="Used in" className="flex flex-wrap gap-1.5 pt-0.5">
      {uses.map((u) => {
        const Icon = u.kind === "role" ? BriefcaseBusiness : FolderKanban;
        return (
          <li
            key={u.id}
            title={u.kind === "role" ? `Role: ${u.label}` : `Project: ${u.label}`}
            className="inline-flex max-w-full items-center gap-1 rounded-full border border-border bg-muted px-2 py-0.5 text-[11px] text-muted-foreground"
          >
            <Icon aria-hidden className="size-3 shrink-0" />
            <span className="sr-only">{u.kind === "role" ? "Role:" : "Project:"}</span>
            <span className="truncate">{u.label}</span>
          </li>
        );
      })}
    </ul>
  );
}
