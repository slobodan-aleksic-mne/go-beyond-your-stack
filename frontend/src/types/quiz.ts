import type { ContentSource } from "./content-source";

/** GET …/path/steps/{skill}/quiz: AI-written questions, checked by the API; answers stay there. */
export type Quiz = {
  skillId: string;
  source: ContentSource;
  /** Five questions, each one level harder: level 1 (basics) to 5 (expert). */
  questions: {
    id: string;
    level: number;
    text: string;
    options: { id: string; text: string }[];
  }[];
};

/** POST …/path/steps/{skill}/quiz: the answers, question id → option id. */
export type QuizAnswers = { answers: Record<string, string> };

/** The API's score and the level it gives: one level per right answer, at least 1. */
export type QuizResult = {
  correct: number;
  total: number;
  suggestedLevel: number;
  text: string;
  items: { questionId: string; correct: boolean; rightOptionId: string; explanation: string }[];
};
