// Mock only. GET /api/v1/users/{user_id}/goals: a goal is active until its path is finished. A finished
// path is history: its skills are on Profile → Skills and the stack under Experience → Stacks
// learned (a role or project under Experience → Projects), so Gap, Path and Progress step aside.
import type { JourneyState } from "@/types";

import { mockRead } from "../core/mode";
import { scenario } from "../core/scenario";
import { activeStack } from "../core/stacks/session";
import { stepsOf, XP_PER_HOUR } from "../core/stacks/spec";
import { homeStackOffer } from "./homeOffer";

export function journeyState(): JourneyState {
  const s = scenario();
  const a = activeStack();
  const steps = a ? stepsOf(a.spec) : [];
  if (!s.goal || !a || a.done < steps.length)
    return { active: Boolean(s.goal), finished: null, homeStackOffer: null };
  const hours = steps.reduce((h, x) => h + x.hours, 0);
  const meta = s.goalMeta;
  const name = meta?.title ?? a.spec.title;
  return {
    active: false,
    finished: {
      title: `${name} is complete`,
      text: `${steps.length} steps · ${hours} h · ${hours * XP_PER_HOUR} XP. Your levels are on Profile → Skills.`,
      savedIn: meta
        ? "Saved under Profile → Experience → Projects."
        : "Saved under Profile → Experience → Stacks learned.",
    },
    homeStackOffer: homeStackOffer(),
  };
}

export const fetchJourney = () => mockRead(journeyState, 80);
