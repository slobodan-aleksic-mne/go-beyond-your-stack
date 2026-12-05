import type { Goal } from "./goal";

export type ProfileUpdate = {
  displayName: string;
  headline: string;
  homeStack: string;
};

export type Profile = ProfileUpdate & {
  userId: string;
  /** The one active goal, or null before the user sets one. */
  goal: Goal | null;
};
