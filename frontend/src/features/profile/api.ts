import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { keys } from "@/api/keys";
import type { GoalCreate, Profile, ProfileUpdate } from "@/types";

import profileMock from "./mocks/profile.json";

// Mock state: persists until reload. Each function keeps the signature of its real endpoint.
let profileState = structuredClone(profileMock) as Profile;

/** GET /api/users/{userId}/profile */
export async function getProfile(_userId: string): Promise<Profile> {
  return profileState;
}

/** PUT /api/users/{userId}/profile */
export async function updateProfile(_userId: string, input: ProfileUpdate): Promise<Profile> {
  profileState = { ...profileState, ...input };
  return profileState;
}

/**
 * PUT /api/users/{userId}/goal — the API deactivates the old goal, saves the new one and
 * replans. Mock only: the tier is decided by the API, so the mock leaves it empty.
 */
export async function setGoal(_userId: string, input: GoalCreate): Promise<Profile> {
  profileState = { ...profileState, goal: { ...input, id: crypto.randomUUID(), tier: null } };
  return profileState;
}

export function useProfile(userId: string) {
  return useQuery({ queryKey: keys.profile(userId), queryFn: () => getProfile(userId) });
}

export function useUpdateProfile(userId: string) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (input: ProfileUpdate) => updateProfile(userId, input),
    onSuccess: () => qc.invalidateQueries({ queryKey: keys.profile(userId) }),
  });
}

export function useSetGoal(userId: string) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (input: GoalCreate) => setGoal(userId, input),
    onSuccess: () => {
      // A new goal changes the gap and creates a new path version.
      for (const key of [keys.profile, keys.gap, keys.path, keys.history]) {
        void qc.invalidateQueries({ queryKey: key(userId) });
      }
    },
  });
}
