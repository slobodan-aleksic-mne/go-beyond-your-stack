import type { HomeStackOffer } from "./progress";

/** Whether a goal is active (read from the goal list). Gap, Path and Progress show only then. */
export type JourneyState = {
  active: boolean;
  /** The goal just finished, where it was saved, and what to do next; null while one is active. */
  finished: { title: string; text: string; savedIn: string } | null;
  homeStackOffer: HomeStackOffer | null;
};
