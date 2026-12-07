// Mock only, deleted with mock-api/. Onboarding, the demo shortcut and the URL switches.
import type { CvApply, OnboardingDraft } from "@/types";

import { setSwitches } from "../core/mode";
import { cvSource } from "../experience/routes";
import { suggestStacks } from "../core/stackSuggest";
import { route } from "../route";
import { applyDraftCv, parseDraftCv } from "./cv";
import { loadDemo } from "./demo";
import { checkDraft, createUser, fetchMe, fetchOptions, searchSkills } from "./endpoints";
import { fetchSession, signIn, signOut } from "./session";

export const onboardingRoutes = [
  route("get", "/me", () => fetchMe()),
  route("get", "/session", () => fetchSession()),
  route("post", "/session/sign-out", () => signOut()),
  route("post", "/session/sign-in", ({ body }) => signIn(body as { userId?: string })),
  route("get", "/onboarding/options", () => fetchOptions()),
  route("post", "/onboarding/check", ({ body }) => checkDraft(body as OnboardingDraft)),
  route("get", "/onboarding/skills", ({ query }) =>
    searchSkills(query.q ?? "", query.exclude ? query.exclude.split(",") : []),
  ),
  route("post", "/users", ({ body }) => createUser(body as OnboardingDraft)),
  route("post", "/goal/stack-suggestions", ({ body }) =>
    suggestStacks(body as { description?: string; homeStack?: string }),
  ),
  route(
    "post",
    "/onboarding/cv/parse",
    ({ form }) =>
      parseDraftCv(cvSource(form), JSON.parse(form?.fields.draft ?? "{}") as OnboardingDraft),
    true,
  ),
  route("post", "/onboarding/cv", ({ body }) =>
    applyDraftCv(body as { draft: OnboardingDraft; apply: CvApply }),
  ),
  // Mock only: "Skip to demo profile", and the page's ?llm= / ?conflict= / ?fail= switches.
  route("post", "/demo", () => loadDemo()),
  route("post", "/demo/switches", ({ body }) => setSwitches(body as Record<string, string>)),
];
