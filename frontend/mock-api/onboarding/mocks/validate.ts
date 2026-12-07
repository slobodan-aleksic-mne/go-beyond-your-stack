// Mock only, deleted with the mocks: the API's input validation (name ≤ 60, years 0–60,
// level 1–5, at least `min` skills; 0 makes the step optional), so the wizard shows the same 422 messages it will get.
import type { FieldErrors, OnboardingDraft } from "@/types";

import { chainOf } from "../../core/homeChains";
import { homeStackOf } from "../../core/homeStack";

export function validateDraft(draft: OnboardingDraft, min: number): FieldErrors {
  const errors: FieldErrors = {};
  const name = draft.name.trim();
  if (!name || name.length > 60) errors.name = "Enter your name (up to 60 characters).";
  // The home stack is optional: a newcomer starts every goal from scratch.
  // It is a language from the stack tiers table, optionally with a framework under it.
  if (draft.homeStack && !homeStackOf(draft.homeStack))
    errors.homeStack = "Pick your home stack from the list.";
  for (const s of draft.skills) {
    if (!Number.isInteger(s.years) || s.years < 0 || s.years > 60)
      errors[`years:${s.skillId}`] = "Enter a number from 0 to 60.";
    if (s.level < 1 || s.level > 5) errors[`level:${s.skillId}`] = "Pick a level from 1 to 5.";
  }
  // Each skill the home stack stands for (Python, Django) needs its years and level: they join
  // the profile's skills like any other.
  const home = chainOf(homeStackOf(draft.homeStack));
  if (home && !errors.homeStack) {
    const names = home.label.split(" / ");
    const missing = home.ids.filter(
      (id) =>
        !draft.skills.some((s) => s.skillId === id) ||
        errors[`years:${id}`] ||
        errors[`level:${id}`],
    );
    if (missing.length)
      errors.homeStack = `Enter your years and level for ${missing.map((id) => names[home.ids.indexOf(id)]).join(" and ")}.`;
  }
  if (draft.skills.length < min) errors.skills = `Add at least ${min} skills.`;
  if (!draft.goal) errors.goal = "Pick a goal.";
  else if (draft.goal.type === "project" && !draft.goal.description.trim())
    errors.goal = "Describe the project in a sentence.";
  else if (draft.goal.type === "project" && draft.goal.description.length > 2000)
    errors.goal = "Keep the description under 2,000 characters.";
  return errors;
}
