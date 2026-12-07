// Mock only. What the user already knows before a goal's path: the skills on their profile and
// every skill of a path they finished (PHP on its own, then PHP / Laravel: Modern PHP, Composer
// and PHPUnit are done already). By id and by name, so a graph-built plan matches too. The
// goal's own path is never counted, so doing its steps never removes them from it; nor is a
// path finished after it.
import { scenario } from "../scenario";
import { specBase, stepsOf } from "./spec";

const keyOfVariant = (v: string) => (v.startsWith("stack-") ? v.slice(6) : "");

/** Ids and lowercased names of skills known before `goal`'s path (all paths when omitted). */
export function knownBefore(goal?: string): Set<string> {
  const s = scenario();
  const known = new Set<string>();
  const add = (id: string, name: string) => {
    known.add(id);
    known.add(name.toLowerCase());
  };
  for (const x of s.skills) add(x.skillId, x.name);
  const saved = Object.values(s.savedPaths).flatMap((p) => (p ? [p] : []));
  // In the order they were finished; paths only known finished from a saved path come last.
  const finished = new Set(s.finishedStacks ?? []);
  for (const p of saved) {
    const key = keyOfVariant(p.variant);
    const spec = specBase(key);
    if (spec && p.done >= stepsOf(spec).length) finished.add(key);
  }
  // A finished goal counts only the paths finished before it (PHP before Laravel, not after).
  const order = [...finished];
  const mine = goal ? order.indexOf(goal) : -1;
  for (const [i, key] of order.entries()) {
    if (key === goal || (mine >= 0 && i > mine)) continue;
    for (const k of specBase(key)?.skills ?? []) add(k.id, k.short);
  }
  return known;
}
