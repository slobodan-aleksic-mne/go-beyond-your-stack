// Mock only, deleted with mock-api/. Onboarding, sessions and the URL switches.
import type { OnboardingDraft } from "@/types";

import { setSwitches } from "../core/mode";
import { suggestStacks } from "../core/stackSuggest";
import { onePage } from "../optionPage";
import { created, route } from "../route";
import { loadDemo } from "./demo";
import { checkDraft, createUser, fetchOptions, searchSkills } from "./endpoints";
import { fetchSession, signIn, signOut } from "./session";

/** POST /api/v1/sessions: sign in as a saved profile, or { demo: true } as the demo user. */
const startSession = (body: { userId?: string; demo?: boolean }) =>
  (body.demo ? loadDemo() : signIn(body)).then(() => fetchSession());

export const onboardingRoutes = [
  route("get", "/v1/skills", ({ query }) =>
    searchSkills(query.q ?? "", query.exclude ? query.exclude.split(",") : []).then(onePage),
  ),
  route("get", "/v1/onboarding-options", () => fetchOptions()),
  route("post", "/v1/onboarding-checks", ({ body }) => checkDraft(body as OnboardingDraft)),
  route("post", "/v1/stack-suggestions", ({ body }) =>
    suggestStacks(body as { description?: string; homeStack?: string }),
  ),
  created("/v1/users", ({ body }) => createUser(body as OnboardingDraft)),
  // No accounts yet (auth is decided at the end): the one session is "current".
  created("/v1/sessions", ({ body }) => startSession(body as { userId?: string; demo?: boolean })),
  route("get", "/v1/sessions/current", () => fetchSession()),
  route("delete", "/v1/sessions/current", () => signOut()),
  // Dev only, not part of the contract: the page's ?llm= / ?conflict= / ?fail= / ?missed= switches.
  route("post", "/demo/switches", ({ body }) => setSwitches(body as Record<string, string>)),
];
