// Mock only. Why a step sits where it does, when no carry-over explains it: the steps it builds
// on, by name, so each step's reason says something of its own.
import type { StackSkill } from "./spec";

const list = (names: string[]) =>
  names.length > 1 ? `${names.slice(0, -1).join(", ")} and ${names[names.length - 1]}` : names[0];

/** "Builds on LangChain, so it comes right after it." or, with nothing before it, "Comes first". */
export function orderWhy(skill: StackSkill, skills: StackSkill[]): string {
  const names = skill.needs.flatMap((id) => {
    const need = skills.find((s) => s.id === id);
    return need ? [need.short] : [];
  });
  if (names.length === 0) return `${skill.short} comes first: the other steps build on it.`;
  const it = names.length > 1 ? "them" : "it";
  return `Builds on ${list(names)}, so it comes after ${it}.`;
}
