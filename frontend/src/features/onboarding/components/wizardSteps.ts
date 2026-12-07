import type { OnboardingDraft, WizardStepId } from "@/types";

/** The wizard's steps in order, their titles, and the empty draft it starts from. */
export const ORDER: WizardStepId[] = ["name", "home", "skills", "goal"];
export const TITLES = {
  name: "Your name",
  home: "Home stack",
  skills: "Your skills",
  goal: "Your goal",
};
export const empty: OnboardingDraft = {
  name: "",
  homeStack: "",
  skills: [],
  goal: null,
  cv: null,
  confirmed: [],
};
