/** Query key factory, shared by all features. */
export const keys = {
  me: ["me"] as const,
  health: ["health"] as const,
  onboardingOptions: ["onboarding-options"] as const,
  homeStackCard: (stack: string) => ["home-stack-card", stack] as const,
  onboardingCheck: (draft: string) => ["onboarding-check", draft] as const,
  profile: (userId: string) => ["profile", userId] as const,
  goalCard: (userId: string) => ["goal-card", userId] as const,
  goalPreview: (userId: string, choice: string) => ["goal-preview", userId, choice] as const,
  experience: (userId: string) => ["experience", userId] as const,
  userSkills: (userId: string, filter = "all", sort = "recent") =>
    ["user-skills", userId, filter, sort] as const,
  skillSearch: (scope: string, query: string) => ["skill-search", scope, query] as const,
  gap: (userId: string) => ["gap", userId] as const,
  path: (userId: string) => ["path", userId] as const,
  stepContent: (userId: string, skillId: string) => ["step-content", userId, skillId] as const,
  checklist: (userId: string, skillId: string) => ["checklist", userId, skillId] as const,
  progress: (userId: string) => ["progress", userId] as const,
  journey: (userId: string) => ["journey", userId] as const,
  quiz: (userId: string, skillId: string, attempt: number) =>
    ["quiz", userId, skillId, attempt] as const,
  schedule: (userId: string) => ["schedule", userId] as const,
};

/** Every query a path change touches (a finished goal also joins experience); invalidated together. */
export const journeyKeys = [
  ["gap"],
  ["path"],
  ["progress"],
  ["journey"],
  ["goal-card"],
  ["goal-options"],
  ["profile"],
  ["user-skills"],
  ["experience"],
  ["checklist"],
  ["skill-search"],
  ["schedule"],
];
