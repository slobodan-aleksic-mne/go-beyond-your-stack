// Mock only. The three badges of a stack path, derived from the steps done (never stored).
import type { Badge } from "@/types";

import type { StackSpec, Step } from "./spec";

/** The badges this stack can give and which are earned after `done` steps. A badge that can't be
 * earned here is left out: no carry-over (PHP from TypeScript) means no Bridge builder. */
export function stackBadges(spec: StackSpec, steps: Step[], done: number): Badge[] {
  const finished = (n: number) => steps.slice(0, n);
  const bridged = (n: number) => finished(n).filter((s) => s.skill?.carry).length;
  const newId = spec.skills.find((s) => s.newConcept)?.id;
  const carries = Math.min(3, bridged(steps.length));
  const rules = [
    ...(carries
      ? [
          {
            id: "bridge",
            title: "Bridge builder",
            description: `Finished ${carries} ${carries === 1 ? "skill" : "skills"} that carry over from your stack`,
            need: carries,
            got: (n: number) => Math.min(carries, bridged(n)),
          },
        ]
      : []),
    ...(newId
      ? [
          {
            ...spec.badgeNew,
            need: 1,
            got: (n: number) => (finished(n).some((s) => s.id === newId) ? 1 : 0),
          },
        ]
      : []),
    {
      id: "boss",
      // Named after its capstone, so two finished paths' boss badges tell apart.
      title: `Boss: ${spec.capstone.name}`,
      description: "Ship the capstone",
      need: 1,
      got: (n: number) => (n === steps.length ? 1 : 0),
    },
  ];
  return rules.map((r) => {
    const earned = r.got(done) >= r.need;
    const before = done > 0 && r.got(done - 1) >= r.need;
    const { id, title, description } = r;
    return {
      id,
      title,
      description,
      progress: `${r.got(done)}/${r.need}`,
      earned,
      isNew: earned && !before,
    };
  });
}
