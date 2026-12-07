// Mock only. What the LLM writes for a step when AI assistance is on: a longer lesson and the
// answers to the fixed "explain more" actions. Built from the step's own data (what it builds
// on, the carry-over, the exercise, the target level), as the real prompt would be.
import type { ExplainAction, ExplainAnswer, ExplainKind, LessonSection } from "@/types";

import { scenario } from "../scenario";
import { findStep } from "./edits";
import { frameworkPair } from "./frameworkSnippets";
import type { StackSkill, StackSpec } from "./spec";

/** The user's home language: the first part of "Python / Django". */
const homeLanguage = () => scenario().user?.homeStack?.split(" / ")[0]?.trim() ?? "";

const needNames = (s: StackSkill, spec: StackSpec) =>
  s.needs.flatMap((id) => spec.skills.find((x) => x.id === id)?.short ?? []);

/** The step's lesson: what it is, from what you know, how to learn it, what to watch out for. */
export function lessonFor(skillId: string): LessonSection[] | null {
  const found = findStep(skillId);
  const s = found?.step.skill;
  if (!found || !s) return null;
  const needs = needNames(s, found.spec);
  const home = homeLanguage();
  const known = !s.carry && !s.code && s.tier !== 1 ? frameworkPair(skillId)?.fromName : undefined;
  return [
    {
      title: "The idea",
      text: `${s.short} is a ${s.category.toLowerCase()} skill in the ${found.spec.target} stack. ${s.transfer}`,
    },
    {
      title: "From what you know",
      text: s.carry
        ? `${s.carry.text} Keep a ${s.carry.from} version of each example next to the ${s.carry.to} one.`
        : known
          ? `You already know ${known}: the code above shows the same small feature in both. Map what you know first (routes, handlers, the JSON reply), then learn what ${s.short} does differently.`
          : home
            ? `Nothing in ${home} maps one to one onto ${s.short}, so treat it as new: read the official introduction first, then write the smallest example that runs.`
            : `Treat ${s.short} as new: read the official introduction first, then write the smallest example that runs.`,
    },
    {
      title: "How to learn it",
      text: `${needs.length ? `You already finished ${needs.join(" and ")}, which ${s.short} builds on. ` : ""}Work in ${s.exercise.items.length} passes: ${s.exercise.items.map((it, i) => `${i + 1}) ${it}`).join("; ")}. Plan about ${s.hours} h.`,
    },
    {
      title: "Watch out for",
      text: `Aim for level ${s.target}, the step's target, not mastery. Stop when the exercise works and its test passes; the rest of ${s.short} can wait until a project needs it.`,
    },
  ];
}

/** The fixed actions: explain through the home language (only when there is one), an example,
 * common mistakes. */
export function explainActions(skillId: string): ExplainAction[] {
  const s = findStep(skillId)?.step.skill;
  if (!s) return [];
  const home = homeLanguage();
  return [
    ...(home ? [{ kind: "home" as const, label: `Explain it through ${home}` }] : []),
    { kind: "example", label: "Show another example" },
    { kind: "mistakes", label: "Common mistakes" },
  ];
}

/** The AI's answer to one action, or null when the step or action is unknown. */
export function explainAnswer(skillId: string, kind: ExplainKind): ExplainAnswer | null {
  const s = findStep(skillId)?.step.skill;
  const home = homeLanguage();
  if (!s || !explainActions(skillId).some((a) => a.kind === kind)) return null;
  const item = s.exercise.items[1] ?? s.exercise.items[0] ?? `${s.short} is used`;
  const text: Record<ExplainKind, string> = {
    home: s.carry
      ? `In ${home} terms: ${s.carry.text} The difference to keep in mind is where ${s.carry.to} puts the work that ${s.carry.from} did for you.`
      : `In ${home} you would reach for a library and wire it in yourself. ${s.short} plays that role here: install it, configure it once, then call it from one small function, the same way you would add a package to a ${home} project.`,
    example: `A small example to try: ${s.exercise.prompt.charAt(0).toLowerCase()}${s.exercise.prompt.slice(1)} Start with "${item.toLowerCase()}", run it, then change one input and see what breaks.`,
    mistakes: `Common mistakes with ${s.short}: learning every option before the first example runs; copying setup code without knowing what each line does; and skipping the test, which is what proves the step is done.`,
  };
  const title = explainActions(skillId).find((a) => a.kind === kind)?.label ?? "";
  return { kind, title, text: text[kind], source: "ai" };
}
