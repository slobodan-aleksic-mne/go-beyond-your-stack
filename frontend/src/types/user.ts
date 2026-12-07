/** The signed-in user, from the current session. */
export type CurrentUser = { userId: string; displayName: string; homeStack: string };

/** GET /api/v1/sessions/current: who is signed in, and who can sign back in. */
export type SessionView = {
  signedIn: boolean;
  /** The signed-in user; null on a first visit or after signing out. */
  user: CurrentUser | null;
  /** Every saved profile (no accounts): sign back in as any of them. */
  profiles: { userId: string; name: string; homeStack: string }[];
};
