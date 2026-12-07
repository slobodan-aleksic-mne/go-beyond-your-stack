import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { API, command, query, request, send } from "@/api/client";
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
  OptionPageOf,
  SessionView,
  SkillOption,
} from "@/types";

/** POST /api/v1/onboarding-checks: the API's validation of the draft, step by step. */
const checkDraft = (draft: OnboardingDraft) =>
  request<OnboardingCheck>(`${API}/onboarding-checks`, send("POST", draft));

/** GET /api/v1/sessions/current: who is signed in (none until auth: the one session is "current"). */
const fetchSession = () => request<SessionView>(`${API}/sessions/current`);

/** The signed-in user, or null on a first visit (read from the current session). */
export const useMe = () =>
  useQuery({
    queryKey: keys.session,
    queryFn: fetchSession,
    select: (s): CurrentUser | null => s.user,
  });

/** GET /api/v1/onboarding-options */
export const useOnboardingOptions = () =>
  useQuery({
    queryKey: keys.onboardingOptions,
    queryFn: () => request<OnboardingOptions>(`${API}/onboarding-options`),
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

/** GET /api/v1/skills?q=&exclude=: graph skills first; a custom skill when none match. */
export function useSkillSearch(q: string, exclude: string[]) {
  return useQuery({
    queryKey: keys.skillSearch(`onboarding:${exclude.join(",")}`, q),
    queryFn: () => searchSkills(q, exclude),
    enabled: q.trim().length > 0,
    placeholderData: (previous) => previous,
  });
}

/** The public skill search (one page is enough for a search box). */
export const searchSkills = (q: string, exclude: string[]) =>
  request<OptionPageOf<SkillOption>>(
    `${API}/skills${query({ q, exclude: exclude.join(",") || undefined })}`,
  ).then((p) => p.items);

/** POST /api/v1/users: user, skills and goal in one transaction. Every cached query is stale after. */
export function useCreateUser() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (draft: OnboardingDraft) =>
      request<CurrentUser>(`${API}/users`, send("POST", draft)),
    onSuccess: () => client.resetQueries(),
  });
}

/** POST /api/v1/cv-analyses (multipart) with the draft, so it marks what is already added. */
export const useParseDraftCv = (draft: OnboardingDraft) =>
  useMutation({
    mutationFn: (src: CvSourceFile) =>
      request<CvImport>(`${API}/cv-analyses`, {
        method: "POST",
        body: cvForm(src, { draft: JSON.stringify(draft) }),
      }),
  });

/** POST /api/v1/cv-applications: the ticked items merged into the draft; levels never drop. */
export const useApplyDraftCv = () =>
  useMutation({
    mutationFn: (body: { draft: OnboardingDraft; apply: CvApply }) =>
      request<OnboardingDraft>(`${API}/cv-applications`, send("POST", body)),
  });

/** GET /api/v1/sessions/current: whether someone is signed in, and who can sign back in. */
export const useSession = () => useQuery({ queryKey: keys.session, queryFn: fetchSession });

/** A session write: the profile is kept; every cached query resets. */
function useSessionWrite<T = void>(fn: (input: T) => Promise<unknown>) {
  const client = useQueryClient();
  return useMutation({ mutationFn: fn, onSuccess: () => client.resetQueries() });
}

/** POST /api/v1/sessions { userId }: back in as one of the saved profiles. */
export const useSignIn = () =>
  useSessionWrite((body: { userId: string }) => request(`${API}/sessions`, send("POST", body)));
/** POST /api/v1/sessions { demo: true }: "Skip to demo profile" signs in as Ana. */
export const useLoadDemo = () =>
  useSessionWrite(() => request(`${API}/sessions`, send("POST", { demo: true })));
/** DELETE /api/v1/sessions/current: signs out. */
export const useSignOut = () =>
  useSessionWrite(() => command(`${API}/sessions/current`, send("DELETE")));
