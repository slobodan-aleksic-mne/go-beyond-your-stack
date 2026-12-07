// Mock only, deleted with mock-api/. The profile, goal and rename routes.
import { goalImpactOf } from "./goalImpact";
import { ApiError } from "@/api/client";
import type { GoalChoice, StackOption } from "@/types";
import { optionPage } from "../optionPage";
import { homeStackCard } from "../core/homeStackCard";

import { mockRead, mockWrite } from "../core/mode";
import { scenario, updateScenario } from "../core/scenario";
import { GOAL_ROLES } from "../core/roles";
import { created, route } from "../route";
import { setHomeStack } from "../progress/homeOffer";
import { signedInId } from "../onboarding/session";
import { knownBefore } from "../core/stacks/owned";
import { fetchGoals, previewGoal, switchGoal } from "./goal";
import { fetchPathBadges } from "./badges";
import { fetchProfile } from "./read";
import data from "./mocks/profile.json";
import { goalStackOptions, stackOptionsFor } from "../core/goalStacks";
import { homeStackOptions } from "../core/homeStack";

const stacksByHome = data.goalStacksByHome as Partial<Record<string, StackOption[]>>;
const homeOf = () => scenario().user?.homeStack ?? "";
/** The signed-in user's skills, so the goal list shows their own head start (not in onboarding). */
const mine = () => (signedInId() ? knownBefore() : undefined);

/** GET …/goal-options: stacks with distance from the home stack, and project examples. */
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

/** PATCH /api/v1/users/{user_id} { name }: the name, validated by the API (required, up to 60). */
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
  route("get", "/v1/goal-roles", ({ query }) =>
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
  route("get", "/v1/goal-stacks", ({ query }) =>
    mockRead(
      () => optionPage(goalStackOptions(query.home ?? "", stacksByHome, mine()), query),
      120,
    ),
  ),
  route("get", "/v1/home-stacks/:stack", ({ params }) =>
    mockRead(() => homeStackCard(params.stack ?? ""), 80),
  ),
  route("get", "/v1/home-stacks", ({ query }) =>
    mockRead(() => optionPage(homeStackOptions(), query), 120),
  ),
  route("get", "/v1/users/:id", ({ params }) => fetchProfile(params.id ?? "")),
  route("get", "/v1/users/:id/paths/:path/badges", ({ params }) =>
    fetchPathBadges(params.path ?? ""),
  ),
  // PATCH: the name, or the home stack (from the list, or Progress's offer); returns the user.
  route("patch", "/v1/users/:id", ({ params, body }) => {
    const b = body as { name?: string; homeStack?: string };
    const write = b.homeStack !== undefined ? setHomeStack(b.homeStack) : rename(b.name ?? "");
    return write.then(() => fetchProfile(params.id ?? ""));
  }),
  route("get", "/v1/users/:id/goal-options", () => fetchGoalOptions()),
  route("get", "/v1/users/:id/goals", () => fetchGoals()),
  // The rows, plus the same impact as chips (computed while the state is unchanged: a dry run).
  route("post", "/v1/users/:id/goal-previews", ({ body }) => {
    const choice = body as GoalChoice;
    const change = goalImpactOf(choice);
    return previewGoal(choice).then((p) => ({ ...p, change: p.isCurrent ? null : change }));
  }),
  created("/v1/users/:id/goals", ({ body }) =>
    switchGoal(body as GoalChoice).then(() => fetchGoals().then((g) => g.items[0])),
  ),
];
