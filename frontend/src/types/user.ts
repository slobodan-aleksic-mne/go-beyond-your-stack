/** The signed-in user, from the current session. */
export type CurrentUser = { userId: string; displayName: string; homeStack: string };

/** GET /api/v1/sessions/current: who is signed in, and who can sign back in. */
export type SessionView = {
  signedIn: boolean;
  /** The signed-in user; null on a first visit or after signing out. */
  user: CurrentUser | null;
  /** This browser's profiles: sign back in as any of them. */
  profiles: { userId: string; name: string; homeStack: string }[];
  /** Where the app opens: the wizard, Profile, or Progress in the middle of a path. */
  startPage: string;
};
