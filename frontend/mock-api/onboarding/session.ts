// Mock only, deleted with mock-api/. Sign out and back in. There are no accounts (a deliberate
// scope cut): every profile set up here is kept, and signing out only ends the session.
import { ApiError } from "@/api/client";
import type { SessionView } from "@/types";

import { mockRead, mockWrite } from "../core/mode";
import { scenario, switchUser, type Scenario } from "../core/scenario";
import { currentUserId, savedUsers } from "../core/store";
import { homeStackOf } from "../core/homeStack";

const profiles = () =>
  savedUsers().flatMap(([userId, raw]) => {
    const u = (raw as Partial<Scenario>).user;
    return u ? [{ userId, name: u.name, homeStack: homeStackOf(u.homeStack) }] : [];
  });

/** GET /api/session: whether someone is signed in, and the saved profiles to sign in as. */
export function fetchSession(): Promise<SessionView> {
  return mockRead(() => ({ signedIn: !!scenario().user, profiles: profiles() }), 80);
}

/** POST /api/session/sign-out: ends the session and keeps the profile; idempotent. */
export function signOut(): Promise<void> {
  return mockWrite(() => switchUser(null));
}

/** POST /api/session/sign-in { userId }: back in as a saved profile. */
export function signIn(body: { userId?: string }): Promise<void> {
  return mockWrite(() => {
    const id = body.userId ?? "";
    if (!profiles().some((p) => p.userId === id))
      throw new ApiError(404, "There is no saved profile with that id. Start the setup.");
    switchUser(id);
  });
}

/** The signed-in user's id; null when no one is. */
export const signedInId = (): string | null => (scenario().user ? currentUserId() : null);
