// Mock only. A user with no home stack who finishes a path is offered its stack as their home
// stack (on Progress, in the "every step is done" card); setting it is one write.
import { ApiError } from "@/api/client";
import type { HomeStackOffer } from "@/types";

import { mockWrite } from "../core/mode";
import { scenario, updateScenario } from "../core/scenario";
import { activeStack } from "../core/stacks/session";
import { stepsOf } from "../core/stacks/spec";
import { offeredHomeStack } from "../core/homeStack";
import { homeStackNames } from "../profile/homeStacks";

/** The offer when the path is finished and the profile has no home stack; null otherwise. */
export function homeStackOffer(): HomeStackOffer | null {
  const s = scenario();
  const a = activeStack();
  if (!s.user || s.user.homeStack.trim() || !a || a.done < stepsOf(a.spec).length) return null;
  // The home stack is a language: the one the finished path was written in.
  // The finished path's chain: "Rust / Axum" for that stack, "Rust" for the language alone.
  const stack = offeredHomeStack(a.key, s.goalMeta?.stackLabel ?? a.spec.title);
  if (!stack) return null;
  return {
    stack,
    title: "Make it your home stack?",
    text: `You have no home stack yet. Your home stack is the language (and framework) you know best: it sets the distance and head start of every goal. You just finished a path in ${stack}.`,
    action: `Make ${stack} my home stack`,
  };
}

/** PUT /api/users/{id}/home-stack { homeStack }: a stack from the list; the profile keeps it. */
export function setHomeStack(homeStack: string): Promise<{ message: string }> {
  return mockWrite(() => {
    const s = scenario();
    if (!s.user) throw new ApiError(404, "Create your profile first.");
    if (!homeStackNames().includes(homeStack))
      throw new ApiError(422, "Pick a home stack from the list.", {
        homeStack: "Pick your home stack from the list.",
      });
    updateScenario({ user: { ...s.user, homeStack } });
    return { message: `${homeStack} is now your home stack` };
  });
}
