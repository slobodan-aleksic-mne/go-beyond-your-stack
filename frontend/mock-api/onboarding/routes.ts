// Mock only, deleted with mock-api/. Onboarding, sessions, CV analysis and the URL switches.
import type { CvApply, OnboardingDraft } from "@/types";

import { setSwitches } from "../core/mode";
import { cvSource } from "../experience/routes";
import { parseCv } from "../experience/cv";
import { suggestStacks } from "../core/stackSuggest";
import { onePage } from "../optionPage";
import { created, route } from "../route";
import { applyDraftCv, parseDraftCv } from "./cv";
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
  // One CV analysis for both places: with the wizard's draft, or for a signed-in user's profile.
  route(
    "post",
    "/v1/cv-analyses",
    ({ form }) =>
      form?.fields.draft
        ? parseDraftCv(cvSource(form), JSON.parse(form.fields.draft) as OnboardingDraft)
        : parseCv(cvSource(form)),
    true,
  ),
  route("post", "/v1/cv-applications", ({ body }) =>
    applyDraftCv(body as { draft: OnboardingDraft; apply: CvApply }),
  ),
  created("/v1/users", ({ body }) => createUser(body as OnboardingDraft)),
  // No accounts yet (auth is decided at the end): the one session is "current".
  created("/v1/sessions", ({ body }) => startSession(body as { userId?: string; demo?: boolean })),
  route("get", "/v1/sessions/current", () => fetchSession()),
  route("delete", "/v1/sessions/current", () => signOut()),
  // Dev only, not part of the contract: the page's ?llm= / ?conflict= / ?fail= / ?missed= switches.
  route("post", "/demo/switches", ({ body }) => setSwitches(body as Record<string, string>)),
];
