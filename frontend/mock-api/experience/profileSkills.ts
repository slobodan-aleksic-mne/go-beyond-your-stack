// Mock of the API step that keeps the profile in line with experience: every skill linked to a
// role or project is on the profile. New ones get the chosen level and the item's years; existing
// ones keep the higher level and the higher years (nothing ever goes down).
import { scenario } from "../core/scenario";
import { stackSkillInfo } from "../core/stacks/content";
import { withParents } from "../core/parents";
import type { SkillLink, UserSkill } from "@/types";

import data from "./mocks/experience.json";

const byId = new Map(data.catalog.map((c) => [c.skillId, c]));
const THIS_YEAR = 2026;

/** Years a role or project covers: 2021 to now is 5; one inside a single year counts as 1. */
export const spanYears = (from: number, to: number | null) => Math.max(1, (to ?? THIS_YEAR) - from);

type Dated = { startYear: number; endYear: number | null; skills: SkillLink[] };

/** Each linked skill with the years of the role or project it was used in. */
export const datedLinks = (...items: Dated[]) =>
  items.flatMap((x) =>
    x.skills.map((link) => ({ link, years: spanYears(x.startYear, x.endYear) })),
  );

/** The profile's skills after linking these (skill, years) pairs; and what changed. */
export function mergeSkills(links: { link: SkillLink; years: number }[]): {
  skills: UserSkill[];
  added: number;
  updated: number;
} {
  const skills = [...scenario().skills];
  let added = 0;
  let updated = 0;
  for (const { link, years } of links) {
    const i = skills.findIndex((s) => s.skillId === link.skillId);
    const have = skills[i];
    if (!have) {
      // A path skill (e.g. Elixir syntax) keeps its graph name and category, never "Custom".
      const known = byId.get(link.skillId) ?? stackSkillInfo(link.skillId);
      skills.push({
        skillId: link.skillId,
        name: known?.name ?? link.name.trim().slice(0, 80),
        category: known?.category ?? "Custom",
        years,
        level: link.level,
        source: "profile",
      });
      added += 1;
      continue;
    }
    const next = {
      ...have,
      level: Math.max(have.level, link.level),
      years: Math.max(have.years ?? 0, years),
    };
    if (next.level !== have.level || next.years !== have.years) {
      skills[i] = next;
      updated += 1;
    }
  }
  const full = withParents(skills);
  return { skills: full, added: added + full.length - skills.length, updated };
}

/** e.g. "Backend Engineer added · 2 skills added to your profile, 1 updated". */
export function savedMessage(
  what: string,
  added: number,
  updated: number,
  verb: "added" | "saved" = "added",
): string {
  const parts = [
    added && `${added} ${added === 1 ? "skill" : "skills"} added to your profile`,
    updated && `${updated} updated`,
  ].filter(Boolean);
  return parts.length ? `${what} ${verb} · ${parts.join(", ")}` : `${what} ${verb}`;
}
