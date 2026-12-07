// Mock only, deleted with mock-api/. POST /api/goal/stack-suggestions: the AI reads a project
// description and suggests up to three stacks with a reason each (one LLM call in the API). When
// the LLM fails, the fallback matches the description's words to stacks and labels the result.
import { ApiError } from "@/api/client";
import type { StackOption, StackSuggestions } from "@/types";

import data from "../profile/mocks/profile.json";
import { llmMode, mockWrite } from "./mode";
import rules from "./stack-suggestions.json";
import { stackOptionsFor } from "./goalStacks";
import { homeStackOf } from "./homeStack";

type Pick = { id: string; ai: string; match: string };
const byHome = data.goalStacksByHome as Partial<Record<string, StackOption[]>>;
const NOTICE =
  "AI unavailable. These stacks were matched to the words in your description by the skill graph.";

export function suggestStacks(body: {
  description?: string;
  homeStack?: string;
}): Promise<StackSuggestions> {
  return mockWrite(() => {
    const text = (body.description ?? "").trim();
    if (!text || text.length > 2000)
      throw new ApiError(422, "Describe the project in 1 to 2,000 characters.", {
        description: "Describe the project in a sentence.",
      });
    const home = body.homeStack ?? "";
    const all = stackOptionsFor(homeStackOf(home), byHome);
    const lower = text.toLowerCase();
    const hits = rules.rules.flatMap((r) => {
      const word = r.words.find((w) => lower.includes(w));
      return word ? r.stacks.map((s) => ({ ...s, word })) : [];
    });
    const failing = llmMode() === "failing";
    const nearest = all.slice(0, 2).map((s) => ({ id: s.id, ai: "", match: "", word: "" }));
    const picks: (Pick & { word: string })[] = hits.length
      ? hits
      : failing
        ? nearest
        : rules.default.map((s) => ({ ...s, word: "" }));
    const unique = picks.filter((p, i) => picks.findIndex((q) => q.id === p.id) === i).slice(0, 3);
    const stacks = unique.flatMap((p, i) => {
      const s = all.find((x) => x.id === p.id);
      if (!s) return [];
      const reason = !failing
        ? p.ai
        : p.word
          ? `Matches “${p.word}” (${p.match}).`
          : "Closest to your home stack in the skill graph.";
      return [{ stackId: s.id, label: s.label, distance: s.distance, reason, best: i === 0 }];
    });
    return {
      source: failing ? "fallback" : "ai",
      notice: failing ? NOTICE : null,
      stacks,
      others: all
        .filter((s) => !stacks.some((x) => x.stackId === s.id))
        .map((s) => ({ stackId: s.id, label: s.label })),
    };
  }, 700);
}
