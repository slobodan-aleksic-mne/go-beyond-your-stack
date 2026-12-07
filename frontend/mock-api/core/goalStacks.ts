// Mock only. The goal stacks: the same language → framework chains as the home stacks (every row
// of STACK_TIERS.md and the skill graph under it), nearest language first, each language followed
// by its frameworks one level in. A chain with a hand-written plan uses it; any other gets a plan
// built from the skill graph ("g-…"). The user's own language and its frameworks are left out.
import type { SelectOption, StackOption } from "@/types";

import { withHeadStart } from "./goalHeadStart";
import { graphKey, homeChains, type HomeChain } from "./homeChains";
import { GRAPH_NAME, TIER_SKILL } from "./skillGraph";
import { goalStackLabel, rowOf, tierDistance } from "./homeStack";
import { languageDescription, languageKey, stackKeyOf } from "./stacks/languageSpec";
import { STACKS, stackSpec } from "./stacks/spec";

type ByHome = Partial<Record<string, StackOption[]>>;
const ORDER = { close: 0, medium: 1, far: 2 };
/** The tiers rows' languages by name, so "JavaScript / TypeScript" reads as a language. */
const LANGUAGE_NAMES = new Set([
  ...Object.values(TIER_SKILL).map((id) => GRAPH_NAME[id] ?? id),
  ...homeChains()
    .filter((c) => c.ids.length === 1)
    .map((c) => c.label),
]);
const plural = (n: number) => `${n} core ${n === 1 ? "skill" : "skills"}`;

/** Hand-written goals by the label they show: "Rust / Axum" → rust, "Rust" → rust-lang. */
function handKeys(known: Map<string, StackOption>): Map<string, string> {
  const keys = [...new Set([...Object.keys(STACKS), ...known.keys()])];
  return new Map(
    keys.flatMap((k) => {
      const label = goalStackLabel(k) || (STACKS[k]?.title ?? "");
      return label && (stackSpec(k) || k === "elixir") ? [[label, k] as [string, string]] : [];
    }),
  );
}

function optionOf(key: string, label: string, depth: number, known?: StackOption): StackOption {
  const spec = stackSpec(key);
  const lang = key.endsWith("-lang") ? languageDescription(stackKeyOf(key)) : "";
  const names = label.split(" / ");
  // The count matches the skill chips the card lists (every skill of the plan).
  const core = spec?.skills.length;
  const head = spec?.headStart ?? Number(/^(\d+)%/.exec(known?.summary ?? "")?.[1] ?? 0);
  return {
    id: key,
    label,
    distance: null,
    description:
      known?.description ||
      lang ||
      (depth
        ? `${names[names.length - 1]} on ${names[names.length - 2]}, from the skill graph.`
        : `${label} on its own: the language, its tests and a small tool.`),
    summary: core === undefined ? (known?.summary ?? "") : `${head}% head start · ${plural(core)}`,
    skills: spec
      ? spec.skills.map((k) => ({ name: k.short, level: k.target }))
      : (known?.skills ?? []),
    depth,
  };
}

/** Goal stacks for a home stack (see the file comment); `have` makes the head start the user's. */
export function stackOptionsFor(home: string, byHome: ByHome, have?: Set<string>): StackOption[] {
  const known = new Map(Object.values(byHome).flatMap((l) => (l ?? []).map((s) => [s.id, s])));
  const byLabel = handKeys(known);
  const row = rowOf(home);
  const chains = homeChains().filter((c) => c.row !== row);
  const used = new Set<string>();
  const options: (StackOption & { row: string })[] = [];
  const add = (c: Pick<HomeChain, "row">, key: string, label: string, depth: number) => {
    used.add(key);
    const o = withHeadStart(optionOf(key, label, depth, known.get(key)), have);
    options.push({ ...o, row: c.row, distance: row ? tierDistance(home, key) : null });
  };
  for (const c of chains)
    add(c, byLabel.get(c.label) ?? graphKey(c.label), c.label, c.ids.length - 1);
  // Hand-written goals that are no chain ("TypeScript / Express"): under their language.
  for (const [label, key] of byLabel) {
    if (used.has(key) || key.endsWith("-lang")) continue;
    const lang = options.find((o) => o.depth === 0 && o.id === languageKey(key));
    if (!lang || (row && lang.row === row)) continue;
    const at = options.lastIndexOf(options.filter((o) => o.row === lang.row).at(-1) ?? lang);
    used.add(key);
    const o = withHeadStart(optionOf(key, label, 1, known.get(key)), have);
    options.splice(at + 1, 0, { ...o, row: lang.row, distance: lang.distance });
  }
  // Nearest language first; a stable sort keeps each language's frameworks under it.
  const rank = (o: StackOption) => (o.distance ? ORDER[o.distance] : 0);
  return options.sort((a, b) => rank(a) - rank(b)).map(({ row: _row, ...o }) => o);
}

/** GET /api/v1/goal-stacks?home=: the goal stacks as dropdown options, nearest first. */
export const goalStackOptions = (
  home: string,
  byHome: ByHome,
  have?: Set<string>,
): SelectOption[] =>
  stackOptionsFor(home, byHome, have).map((s) => ({
    value: s.id,
    label: s.label,
    description: s.description,
    detail: `${s.summary} · ${s.skills.map((k) => k.name).join(", ")}`,
    // One line, like the skill search: kind, distance when there is a home stack, head start.
    hint: [
      LANGUAGE_NAMES.has(s.label.split(" / ").at(-1) ?? "") ? "Language" : "Framework",
      s.distance ? { close: "Close", medium: "Medium", far: "Far" }[s.distance] : null,
      /^\d+% head start/.exec(s.summary)?.[0],
    ]
      .filter(Boolean)
      .join(" · "),
    depth: s.depth,
  }));
