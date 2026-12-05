import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { ApiError } from "@/api/client";
import { keys } from "@/api/keys";
import type { PathVersionSummary, PathView, ReplanRequest, StepContent } from "@/types";

import historyMock from "./mocks/history.json";
import pathMock from "./mocks/path.json";
import stepContentMock from "./mocks/step-content.json";

/**
 * The path as the API returns it, plus the views it would return after a step is marked done.
 * Order, next step, blocked flags and diffs are precomputed in the JSON; nothing is derived here.
 */
type PathMock = { current: PathView; afterDone: Record<string, PathView> };

// Mock state: persists until reload. Each function keeps the signature of its real endpoint.
const mock = structuredClone(pathMock) as PathMock;
let pathState: PathView = mock.current;
const historyState = structuredClone(historyMock) as PathVersionSummary[];
const contentState = structuredClone(stepContentMock) as Record<string, StepContent>;

/** GET /api/users/{userId}/path — the active (latest) version. */
export async function getPath(_userId: string): Promise<PathView> {
  return pathState;
}

/** POST /api/users/{userId}/progress/{skillId}/done — idempotent. */
export async function markStepDone(_userId: string, skillId: string): Promise<PathView> {
  const next = mock.afterDone[skillId];
  if (!next) throw new ApiError(422, "The mock data has no result for this step yet.");
  pathState = next;
  return pathState;
}

/**
 * POST /api/users/{userId}/path/replan — saves a new version atomically.
 * Mock only: it checks the expected version like the API does, but creates no new version.
 */
export async function replanPath(_userId: string, input: ReplanRequest): Promise<PathView> {
  if (input.expectedVersion !== pathState.versionNumber) {
    throw new ApiError(409, "The path changed elsewhere.");
  }
  return pathState;
}

/** GET /api/users/{userId}/path/history — newest first. */
export async function getHistory(_userId: string): Promise<PathVersionSummary[]> {
  return historyState;
}

/** GET /api/users/{userId}/path/steps/{skillId}/content — generated once, then cached. */
export async function getStepContent(_userId: string, skillId: string): Promise<StepContent> {
  const content = contentState[skillId];
  if (!content) throw new ApiError(404, "No content for this step yet.");
  return content;
}

export function usePath(userId: string) {
  return useQuery({ queryKey: keys.path(userId), queryFn: () => getPath(userId) });
}

export function useHistory(userId: string) {
  return useQuery({ queryKey: keys.history(userId), queryFn: () => getHistory(userId) });
}

export function useStepContent(userId: string, skillId: string) {
  return useQuery({
    queryKey: keys.stepContent(userId, skillId),
    queryFn: () => getStepContent(userId, skillId),
  });
}

export function useMarkStepDone(userId: string) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (skillId: string) => markStepDone(userId, skillId),
    onSuccess: () => {
      void qc.invalidateQueries({ queryKey: keys.path(userId) });
      void qc.invalidateQueries({ queryKey: keys.gap(userId) });
    },
  });
}

/** On 409 the path is reloaded instead of retried; the caller shows the "path was updated" note. */
export function useReplanPath(userId: string) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (input: ReplanRequest) => replanPath(userId, input),
    onSettled: () => {
      void qc.invalidateQueries({ queryKey: keys.path(userId) });
      void qc.invalidateQueries({ queryKey: keys.history(userId) });
    },
  });
}
