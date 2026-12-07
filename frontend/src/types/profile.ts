/** GET /api/v1/users/{user_id}: who the user is, what the profile drives, badges and four facts. */
export type Profile = {
  userId: string;
  displayName: string;
  homeStack: string;
  /** One line on what the profile drives, e.g. "Moving from Django to Phoenix. …". */
  tagline: string;
  /** One badge per path with earned badges: its logo (a simple-icons slug, null for none), a
   * hover text naming the badges, and the path whose badges open on click. */
  badges: BadgeStack[];
  /** e.g. "2 more to earn on Progress"; null before there is a path. */
  badgesToEarn: string | null;
  /** Experience, home skills, learned on the path, strongest skill. */
  facts: { label: string; value: string; note: string }[];
};

export type BadgeStack = {
  pathId: string;
  title: string;
  icon: string | null;
  earned: number;
  /** "PHP / Laravel · 2 badges: Container keeper, Boss: Build the Laravel API". */
  hint: string;
};
