// Mock only. The home stack is a chain from a language of STACK_TIERS.md's rows down to an
// optional framework ("Python", "Python / Django"). Distance is measured from the language only.
// Older saved values ("Node.js / Express", "C# (.NET)") read as the matching chain.
import type { Distance, SelectOption } from "@/types";

import { chainOf, goalRowOf, homeChains, rowLabel } from "./homeChains";
import tiers from "./stack-tiers.json";
import { STACKS, stackSpec } from "./stacks/spec";
import { languageKey } from "./stacks/languageSpec";

const TIERS = tiers as Record<string, Record<Distance, string[]>>;

/** Older labels that are not a chain, as the chain they mean. */
const LEGACY: Record<string, string> = {
  "Node.js / Express": "JavaScript / Node.js / Express",
  "Ruby / Rails": "Ruby",
  "Java / Spring": "Java / Spring Boot",
  "C# / ASP.NET": "C# / ASP.NET Core",
};
/** The demo tables are keyed by older labels, one per language. */
const DEMO_KEY: Record<string, string> = {
  Python: "Python / Django",
  "JavaScript (Node.js)": "Node.js / Express",
  "TypeScript (Node.js)": "Node.js / Express",
  PHP: "PHP / Laravel",
  Ruby: "Ruby / Rails",
  Java: "Java / Spring",
  "C# (.NET)": "C# / ASP.NET",
  Go: "Go / Gin",
  Kotlin: "Kotlin / Ktor",
};

/** The stored home stack as a chain label, or "" for none or an unknown value. */
export function homeStackOf(raw: string | undefined): string {
  const v = (raw ?? "").trim();
  if (!v) return v;
  // An older label ("TypeScript / Angular") reads as its full chain ("JavaScript / TypeScript / …").
  const chain = chainOf(v);
  if (chain) return chain.label;
  if (LEGACY[v]) return LEGACY[v];
  return TIERS[v] ? rowLabel(v) : "";
}

/** The tiers row a home stack is measured from: its root language. */
export const rowOf = (home: string): string => chainOf(homeStackOf(home))?.row ?? "";

/** The older label the demo tables use for this home stack's language. */
export const legacyKeyOf = (home: string): string => DEMO_KEY[rowOf(home)] ?? "";

/** Close, medium or far from the home stack's language to a goal's, from the tiers table. */
export function tierDistance(home: string, stackId: string): Distance | null {
  const from = rowOf(home);
  const row = TIERS[from];
  const target = goalRowOf(stackId);
  if (!row || !target) return null;
  // TypeScript and JavaScript (Node.js) are one family in STACK_TIERS.md: close to each other.
  if (from.includes("Node.js") && target.includes("Node.js")) return "close";
  const same = (l: string) => l === target || (target.includes("Node.js") && l.includes("Node.js"));
  return (["close", "medium", "far"] as const).find((d) => row[d].some(same)) ?? "far";
}

/** The home stack a finished goal offers: "Rust / Axum" for that stack, "Rust" for the language. */
export const offeredHomeStack = (stackId: string, title: string): string =>
  homeStackOf(title) || rowLabel(goalRowOf(stackId) ?? "");

/** A goal stack's name, as the goal list shows it: "Rust", "Rust / Axum", "TypeScript / Express". */
export function goalStackLabel(id: string): string {
  const spec = stackSpec(id);
  const lang = STACKS[languageKey(id)];
  if (spec && lang) return `${lang.title} / ${spec.target}`;
  if (spec) return spec.title;
  return (
    ({ elixir: "Elixir / Phoenix", python: "Python / Django" } as Record<string, string>)[id] ?? ""
  );
}

/** GET /api/v1/home-stacks: each language, then the frameworks under it one level in per step, with
 * what it is and the skills it stands for, like the goal stacks. */
export function homeStackOptions(): SelectOption[] {
  return homeChains().map((c) => {
    const names = c.label.split(" / ");
    const parent = names[names.length - 2];
    const t = TIERS[c.row];
    return {
      value: c.label,
      label: c.label,
      description: parent
        ? `Builds on ${parent}; distance is measured from ${names[0]}.`
        : `Close to ${t?.close.join(", ") ?? "—"} · far from ${t?.far.join(", ") ?? "—"}`,
      detail: parent ? names.join(" → ") : `Medium: ${t?.medium.join(", ") ?? "—"}`,
      hint: parent ? undefined : "Language",
      depth: names.length - 1,
    };
  });
}

/** Every home stack label, languages first then their frameworks. */
export const homeStackLabels = (): string[] => homeChains().map((c) => c.label);
