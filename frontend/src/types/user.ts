/** GET /api/me → the demo user, or 404 on a first visit (no profile yet). */
export type CurrentUser = { userId: string; displayName: string; homeStack: string };

/** GET /api/session: whether someone is signed in, and who can sign back in. */
export type SessionView = {
  signedIn: boolean;
  /** Every saved profile (no accounts): sign back in as any of them. */
  profiles: { userId: string; name: string; homeStack: string }[];
};
