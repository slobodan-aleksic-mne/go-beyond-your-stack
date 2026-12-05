/**
 * The one demo user (Ana). There is no authentication by design (decision D7), so the id is
 * fixed; it matches the user in the mock data and, later, the seeded demo user.
 */
const DEMO_USER_ID = "00000000-0000-7000-8000-00000000a0a1";

export function useCurrentUser(): string {
  return DEMO_USER_ID;
}
