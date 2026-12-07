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

/** GET /api/v1/sessions/current: who is signed in (null on a first visit), and the saved profiles
 * to sign in as. */
export function fetchSession(): Promise<SessionView> {
  return mockRead(() => {
    const u = scenario().user;
    const id = signedInId();
    const user =
      id && u ? { userId: id, displayName: u.name, homeStack: homeStackOf(u.homeStack) } : null;
    return { signedIn: !!u, user, profiles: profiles() };
  }, 80);
}

/** DELETE /api/v1/sessions/current: ends the session and keeps the profile; idempotent. */
export function signOut(): Promise<void> {
  return mockWrite(() => switchUser(null));
}

/** POST /api/v1/sessions { userId }: back in as a saved profile. */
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
