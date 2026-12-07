import type { HomeStackOffer } from "./progress";

/** GET /api/users/{id}/journey: whether a goal is active. Gap, Path and Progress show only then. */
export type JourneyState = {
  active: boolean;
  /** The goal just finished, where it was saved, and what to do next; null while one is active. */
  finished: { title: string; text: string; savedIn: string } | null;
  homeStackOffer: HomeStackOffer | null;
};
