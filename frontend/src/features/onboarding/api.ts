import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { command, query, request, send } from "@/api/client";
import { cvForm } from "@/api/cvForm";
import { keys } from "@/api/keys";
import type {
  CurrentUser,
  CvApply,
  CvImport,
  CvSourceFile,
  OnboardingCheck,
  OnboardingDraft,
  OnboardingOptions,
  SessionView,
  SkillOption,
} from "@/types";

/** POST /api/onboarding/check: the API's validation of the draft, step by step. */
const checkDraft = (draft: OnboardingDraft) =>
  request<OnboardingCheck>("/api/onboarding/check", send("POST", draft));

/** GET /api/me: the demo user, or null on a first visit. */
export const useMe = () =>
  useQuery({ queryKey: keys.me, queryFn: () => request<CurrentUser | null>("/api/me") });

/** GET /api/onboarding/options */
export const useOnboardingOptions = () =>
  useQuery({
    queryKey: keys.onboardingOptions,
    queryFn: () => request<OnboardingOptions>("/api/onboarding/options"),
  });

export function useOnboardingCheck(draft: OnboardingDraft) {
  return useQuery({
    queryKey: keys.onboardingCheck(JSON.stringify(draft)),
    queryFn: () => checkDraft(draft),
    placeholderData: (previous) => previous,
  });
}

/** Checks a draft now (Continue needs the answer before it opens the next step). */
export function useCheckNow() {
  const client = useQueryClient();
  return (draft: OnboardingDraft) =>
    client.fetchQuery({
      queryKey: keys.onboardingCheck(JSON.stringify(draft)),
      queryFn: () => checkDraft(draft),
    });
}

/** GET /api/onboarding/skills?q=&exclude=: graph skills first; a custom skill when none match. */
export function useSkillSearch(q: string, exclude: string[]) {
  return useQuery({
    queryKey: keys.skillSearch(`onboarding:${exclude.join(",")}`, q),
    queryFn: () =>
      request<SkillOption[]>(`/api/onboarding/skills${query({ q, exclude: exclude.join(",") })}`),
    enabled: q.trim().length > 0,
    placeholderData: (previous) => previous,
  });
}

/** POST /api/users: user, skills and goal in one transaction. Every cached query is stale after. */
export function useCreateUser() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (draft: OnboardingDraft) => request<CurrentUser>("/api/users", send("POST", draft)),
    onSuccess: () => client.resetQueries(),
  });
}

/** POST /api/demo: "Skip to demo profile" loads Ana's demo state. */
export function useLoadDemo() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: () => command("/api/demo", send("POST")),
    onSuccess: () => client.resetQueries(),
  });
}

/** POST /api/onboarding/cv/parse (multipart) with the draft, so it marks what is already added. */
export const useParseDraftCv = (draft: OnboardingDraft) =>
  useMutation({
    mutationFn: (src: CvSourceFile) =>
      request<CvImport>("/api/onboarding/cv/parse", {
        method: "POST",
        body: cvForm(src, { draft: JSON.stringify(draft) }),
      }),
  });

/** POST /api/onboarding/cv: the ticked items merged into the draft; levels never drop. */
export const useApplyDraftCv = () =>
  useMutation({
    mutationFn: (body: { draft: OnboardingDraft; apply: CvApply }) =>
      request<OnboardingDraft>("/api/onboarding/cv", send("POST", body)),
  });

/** GET /api/session: whether someone is signed in, and who can sign back in. */
export const useSession = () =>
  useQuery({ queryKey: ["session"], queryFn: () => request<SessionView>("/api/session") });

/** POST /api/session/sign-out and …/sign-in: the profile is kept; every cached query resets. */
function useSessionWrite<T = void>(path: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (body: T) => command(path, send("POST", body)),
    onSuccess: () => client.resetQueries(),
  });
}

export const useSignOut = () => useSessionWrite("/api/session/sign-out");
/** POST /api/session/sign-in { userId }: back in as one of the saved profiles. */
export const useSignIn = () => useSessionWrite<{ userId: string }>("/api/session/sign-in");
