import { useMutation } from "@tanstack/react-query";

import type { StackSuggestions } from "@/types";

import { API, request, send } from "./client";

/** POST /api/v1/stack-suggestions: the AI suggests stacks for a project description (one LLM
 * call); when it fails, the API matches keywords and labels the result "fallback". Not tied to a
 * user, so the onboarding wizard and the Change goal dialog both use it. */
export const useStackSuggestions = () =>
  useMutation({
    mutationFn: (body: { description: string; homeStack: string }) =>
      request<StackSuggestions>(`${API}/stack-suggestions`, send("POST", body)),
  });
