// Mock only, deleted with mock-api/. The profile, goal and rename routes.
import { goalImpactOf } from "./goalImpact";
import { ApiError } from "@/api/client";
import type { GoalChoice, StackOption } from "@/types";
import { optionPage } from "../optionPage";
import { homeStackCard } from "../core/homeStackCard";

import { mockRead, mockWrite } from "../core/mode";
import { scenario, updateScenario } from "../core/scenario";
import { GOAL_ROLES } from "../core/roles";
import { route } from "../route";
import { signedInId } from "../onboarding/session";
import { knownBefore } from "../core/stacks/owned";
import { fetchGoalCard, previewGoal, switchGoal } from "./goal";
import { fetchPathBadges } from "./badges";
import { fetchProfile } from "./read";
import data from "./mocks/profile.json";
import { goalStackOptions, stackOptionsFor } from "../core/goalStacks";
import { homeStackOptions } from "../core/homeStack";

const stacksByHome = data.goalStacksByHome as Partial<Record<string, StackOption[]>>;
const homeOf = () => scenario().user?.homeStack ?? "";
/** The signed-in user's skills, so the goal list shows their own head start (not in onboarding). */
const mine = () => (signedInId() ? knownBefore() : undefined);

/** GET …/goal/options: stacks with distance from the home stack, and project examples. */
function fetchGoalOptions(): Promise<{
  stacks: StackOption[];
  projectExamples: string[];
  homeStack: string;
}> {
  return mockRead(() => ({
    stacks: stackOptionsFor(homeOf(), stacksByHome, mine()),
    projectExamples: data.projectExamples,
    homeStack: homeOf(),
  }));
}

/** PUT /api/users/{id}: the name, validated by the API (required, up to 60). */
function rename(name: string): Promise<void> {
  return mockWrite(() => {
    const trimmed = name.trim();
    if (!trimmed || trimmed.length > 60)
      throw new ApiError(422, "Check your name.", {
        name: "Enter your name (up to 60 characters).",
      });
    const s = scenario();
    if (s.user) updateScenario({ user: { ...s.user, name: trimmed } });
  });
}

export const profileRoutes = [
  // The roles a goal can aim for: general titles; the stack is picked next to it.
  route("get", "/goal-roles", ({ query }) =>
    mockRead(
      () =>
        optionPage(
          GOAL_ROLES.map((r) => ({ value: r, label: r })),
          query,
        ),
      120,
    ),
  ),
  // The goal stacks for a home stack (the draft's in onboarding, the profile's later), paged.
  route("get", "/goal-stacks", ({ query }) =>
    mockRead(
      () => optionPage(goalStackOptions(query.home ?? "", stacksByHome, mine()), query),
      120,
    ),
  ),
  route("get", "/home-stacks/card", ({ query }) =>
    mockRead(() => homeStackCard(query.stack ?? ""), 80),
  ),
  route("get", "/home-stacks", ({ query }) =>
    mockRead(() => optionPage(homeStackOptions(), query), 120),
  ),
  route("get", "/users/:id/profile", ({ params }) => fetchProfile(params.id ?? "")),
  route("get", "/users/:id/badges/:path", ({ params }) => fetchPathBadges(params.path ?? "")),
  route("put", "/users/:id", ({ body }) => rename((body as { name: string }).name)),
  route("get", "/users/:id/goal/options", () => fetchGoalOptions()),
  route("get", "/users/:id/goal-card", () => fetchGoalCard()),
  // The rows, plus the same impact as chips (computed while the state is unchanged: a dry run).
  route("post", "/users/:id/goal/preview", ({ body }) => {
    const choice = body as GoalChoice;
    const change = goalImpactOf(choice);
    return previewGoal(choice).then((p) => ({ ...p, change: p.isCurrent ? null : change }));
  }),
  route("put", "/users/:id/goal", ({ body }) => switchGoal(body as GoalChoice)),
];
