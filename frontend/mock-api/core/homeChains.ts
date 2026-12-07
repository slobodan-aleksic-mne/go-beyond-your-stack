// Mock only. The home stacks a profile can choose: a language from STACK_TIERS.md's rows, then
// optionally a framework under it, and a framework under that ("JavaScript / Node.js / Express").
// Children come from the skill graph (skills.json + skill_kinds.json) and from the stack goals'
// frameworks that are not in the graph (Gin, Ktor, Axum, Phoenix). Distance uses the root only.
import kinds from "../../../backend/seed/skill_kinds.json";
import { GRAPH_NAME, MINOR, PARENT_OF, TIER_SKILL } from "./skillGraph";
import { STACKS } from "./stacks/spec";
import { stackKeyOf } from "./stacks/languageSpec";

export type HomeChain = {
  label: string;
  row: string;
  ids: string[];
  /** The label without the language's graph ancestors ("TypeScript / Angular"), for older data. */
  short?: string;
};

const ROOT_NAME = kinds.languages as Record<string, string | null>;
/** The stack goals' languages, by stack key (Rust / Axum → "Rust"). */
export const STACK_ROW: Record<string, string> = {
  node: "TypeScript (Node.js)",
  php: "PHP",
  go: "Go",
  kotlin: "Kotlin",
  java: "Java",
  csharp: "C# (.NET)",
  rust: "Rust",
  elixir: "Elixir",
  python: "Python",
  clojure: "Clojure",
};
const STACK_FRAMEWORK: Record<string, string> = { elixir: "Phoenix" };

/** "Golang" shows as "Go"; a row outside the graph shows by its name. */
const rootLabel = (row: string) => {
  const name = ROOT_NAME[row];
  return name === "Golang" ? "Go" : (name ?? row);
};

function build(): HomeChain[] {
  const languages = new Set(Object.values(TIER_SKILL));
  const children = new Map<string, string[]>();
  for (const [child, parent] of Object.entries(PARENT_OF))
    if (parent && !languages.has(child) && !MINOR.has(child))
      children.set(parent, [...(children.get(parent) ?? []), child]);
  const name = (id: string) => GRAPH_NAME[id] ?? id;
  for (const [key, spec] of Object.entries(STACKS)) {
    if (!spec || stackKeyOf(key) !== key) continue;
    STACK_FRAMEWORK[key] ??= spec.target;
  }
  const out: HomeChain[] = [];
  let cut = 0;
  const walk = (row: string, ids: string[], labels: string[]) => {
    const short = cut ? labels.slice(cut).join(" / ") : undefined;
    out.push({ label: labels.join(" / "), row, ids, ...(short ? { short } : {}) });
    const last = ids[ids.length - 1] ?? "";
    const kids = [...(children.get(last) ?? [])].sort((a, b) => name(a).localeCompare(name(b)));
    for (const k of kids) walk(row, [...ids, k], [...labels, name(k)]);
  };
  // As skills.json has it: a language under another one (TypeScript under JavaScript) keeps its
  // own row for distance, but its chains start at that parent and follow its chains.
  const up = (id: string): string[] => {
    const p = PARENT_OF[id];
    return p && languages.has(p) ? [...up(p), p] : [];
  };
  const rows = Object.entries(TIER_SKILL).sort(([, a], [, b]) => up(a).length - up(b).length);
  const placed = new Map<string, number>();
  for (const [row, root] of rows) {
    const above = up(root);
    const start = out.length;
    cut = above.length;
    walk(row, [...above, root], [...above.map(name), rootLabel(row)]);
    cut = 0;
    // Right after the parent language's chains, not at the end of the list.
    const parentEnd = above.length ? placed.get(above[above.length - 1] ?? "") : undefined;
    if (parentEnd !== undefined) out.splice(parentEnd, 0, ...out.splice(start));
    placed.set(root, (parentEnd ?? start) + (out.length - start));
    for (const [key, fw] of Object.entries(STACK_FRAMEWORK)) {
      const id = fw.toLowerCase().replace(/[^a-z0-9]+/g, "-");
      if (STACK_ROW[key] !== row || GRAPH_NAME[id] || out.some((c) => c.ids.includes(id))) continue;
      out.push({ label: `${rootLabel(row)} / ${fw}`, row, ids: [root, id] });
    }
  }
  return out;
}

let chains: HomeChain[] | null = null;
/** Every home stack, each language followed by its frameworks. */
export const homeChains = (): HomeChain[] => (chains ??= build());
export const chainOf = (label: string) =>
  homeChains().find((c) => c.label === label) ?? homeChains().find((c) => c.short === label);
/** The root label of a tiers row: "C# (.NET)" → "C#". */
export const rowLabel = rootLabel;

/** A goal built from the skill graph, keyed by its chain: "Python / Django" → "g-python-django". */
export const graphKey = (label: string) =>
  `g-${label
    .toLowerCase()
    .replace(/#/g, "sharp")
    .replace(/\+/g, "plus")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "")}`;
export const graphChainOf = (key: string) => homeChains().find((c) => graphKey(c.label) === key);

/** The tiers row a goal is measured to: a hand-written stack's language, or the chain's root. */
export const goalRowOf = (id: string): string | undefined =>
  STACK_ROW[stackKeyOf(id)] ?? graphChainOf(id)?.row;
