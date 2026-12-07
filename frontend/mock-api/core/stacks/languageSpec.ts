// Mock only. A language on its own as a goal ("Rust", not "Rust / Axum"): the stack's spec without
// its framework skills, a test step that needs only the language, and a CLI capstone.
import goals from "../language-goals.json";
import type { StackSkill, StackSpec } from "./spec";

type LanguageGoal = {
  /** When the stack title does not start with it ("Node.js / Express" is TypeScript). */
  title?: string;
  drop: string[];
  keep: Partial<Record<string, Partial<Pick<StackSkill, "needs" | "name" | "short">>>>;
  description: string;
  capstone: StackSpec["capstone"];
};
const GOALS = goals as unknown as Partial<Record<string, LanguageGoal>>;

/** "rust" → "rust-lang": the language-only goal of a stack. */
export const LANG_SUFFIX = "-lang";
export const languageKey = (stack: string) => `${stack}${LANG_SUFFIX}`;
/** "rust-lang" → "rust"; a stack key stays as it is. */
export const stackKeyOf = (key: string) =>
  key.endsWith(LANG_SUFFIX) ? key.slice(0, -LANG_SUFFIX.length) : key;

/** The language-only goal's description for the goal picker. */
export const languageDescription = (stack: string) => GOALS[stack]?.description ?? "";

/** The language part of a stack's spec, or undefined when the stack has none. */
export function languageSpec(spec: StackSpec, stack: string): StackSpec | undefined {
  const g = GOALS[stack];
  if (!g) return undefined;
  const dropped = new Set(g.drop);
  const skills: StackSkill[] = [];
  for (const s of spec.skills) {
    const keep = g.keep[s.id];
    if (dropped.has(s.id)) continue;
    if (!keep && s.needs.some((n) => dropped.has(n))) {
      dropped.add(s.id);
      continue;
    }
    skills.push({ ...s, ...keep });
  }
  const language = g.title ?? spec.title.split(" / ")[0] ?? spec.title;
  return { ...spec, title: language, target: language, skills, capstone: g.capstone };
}
