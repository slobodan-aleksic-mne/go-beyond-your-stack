// Mock only. One skill search behind every skill dropdown (onboarding, Profile, role and project
// links, the gap): the demo catalog, then the whole skill graph, each hit with its full chain
// ("JavaScript / TypeScript / Angular") and the parents the user would add with it, then
// "add as custom" when nothing matches exactly. The Rust API has the same one query.
import type { SkillOption } from "@/types";

import data from "../skills/mocks/skills.json";
import { graphOptions } from "./graphCategory";
import { learnedBadge } from "./learned";
import { chainLabel, missingParents } from "./parents";

const catalog: SkillOption[] = data.catalog;

type SearchOptions = {
  /** Ids or lowercased names left out of the results (already held or already offered). */
  exclude?: Set<string>;
  /** What the user has: parents in it are not added again (defaults to `exclude`). */
  have?: Set<string>;
  /** Matches still listed but not pickable, with the reason by id or lowercased name
   * ("You have it", "In your path"): the user sees why, not "Nothing matches". */
  taken?: Map<string, string>;
  /** Offer "add as custom" for typed text with no exact match (default true). */
  custom?: boolean;
};

const all = (): SkillOption[] => {
  const names = new Set(catalog.map((s) => s.name.toLowerCase()));
  return [...catalog, ...graphOptions().filter((g) => !names.has(g.name.toLowerCase()))];
};

/** Up to six matches for typed text; nothing for an empty box (each caller has its own). */
export function graphHits(query: string, opts: SearchOptions = {}): SkillOption[] {
  const q = query.trim().toLowerCase();
  if (!q) return [];
  const exclude = opts.exclude ?? new Set<string>();
  const have = opts.have ?? exclude;
  const taken = opts.taken ?? new Map<string, string>();
  const why = (s: SkillOption) => taken.get(s.skillId) ?? taken.get(s.name.toLowerCase());
  return all()
    .filter((s) => {
      const n = s.name.toLowerCase();
      return n.includes(q) && !exclude.has(s.skillId) && !exclude.has(n);
    })
    .map((s) => ({ ...withChain(s, have), ...(why(s) ? { unavailable: why(s) } : {}) }))
    .sort((a, b) => Number(!!a.unavailable) - Number(!!b.unavailable))
    .slice(0, 6);
}

/** A row with its chain, missing parents and learned badge, as every dropdown shows it. */
export const withChain = (s: SkillOption, have: Set<string>): SkillOption => ({
  ...s,
  learned: learnedBadge(s.skillId),
  parents: missingParents(s.skillId, have),
  chain: chainLabel(s.skillId, s.name),
});

/** "Add as custom" for typed text, unless a listed or known skill has exactly that name. */
export function customOption(query: string, shown: SkillOption[]): SkillOption[] {
  const q = query.trim().toLowerCase();
  if (!q || shown.some((s) => s.name.toLowerCase() === q)) return [];
  if (all().some((s) => s.name.toLowerCase() === q)) return [];
  const name = query.trim().slice(0, 80);
  return [{ skillId: `custom-${q.replace(/\W+/g, "-")}`, name, category: "Custom", custom: true }];
}

/** The full search: graph matches, then "add as custom". */
export function searchAllSkills(query: string, opts: SearchOptions = {}): SkillOption[] {
  const hits = graphHits(query, opts);
  return [...hits, ...(opts.custom === false ? [] : customOption(query, hits))];
}
