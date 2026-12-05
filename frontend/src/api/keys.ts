/** Query key factory, shared by all features. */
export const keys = {
  profile: (userId: string) => ["profile", userId] as const,
  userSkills: (userId: string) => ["user-skills", userId] as const,
  skillSearch: (query: string) => ["skill-search", query] as const,
  gap: (userId: string) => ["gap", userId] as const,
  path: (userId: string) => ["path", userId] as const,
  history: (userId: string) => ["history", userId] as const,
  stepContent: (userId: string, skillId: string) => ["step-content", userId, skillId] as const,
  health: ["health"] as const,
};
