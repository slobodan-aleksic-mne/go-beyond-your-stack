/** Query key factory, shared by all features. */
export const keys = {
  profile: (userId: string) => ["profile", userId] as const,
  gap: (userId: string) => ["gap", userId] as const,
  path: (userId: string) => ["path", userId] as const,
  history: (userId: string) => ["history", userId] as const,
  health: ["health"] as const,
};
