// Mock only. The head start a goal stack row shows, from the signed-in user's skills, so the
// goal list says what the gap will say (a TypeScript user gets 0% on PHP, not the demo's 70%).
import type { StackOption } from "@/types";

import { mockId } from "./skillGraph";
import { headStartFor } from "./stacks/forProfile";
import { stackSpec } from "./stacks/spec";

/** A stack with a plan: its fitted head start; one without (Python / Django): the share of its
 * skills the user already has. */
function headStartOf(s: StackOption, have: Set<string>): number {
  const spec = stackSpec(s.id);
  if (spec) return headStartFor(spec, have);
  const held = s.skills.filter((k) => have.has(mockId(k.name))).length;
  return s.skills.length ? Math.round((held * 100) / s.skills.length) : 0;
}

/** "70% head start · 4 core skills" with this user's head start; unchanged without skills. */
export function withHeadStart(s: StackOption, have: Set<string> | undefined): StackOption {
  if (!have) return s;
  const n = headStartOf(s, have);
  return { ...s, summary: s.summary.replace(/^[^·]*·/, `${n}% head start ·`) };
}
