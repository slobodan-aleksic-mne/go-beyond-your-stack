import type { ContentSource } from "./content-source";

/** GET …/skills/{skill_id}/quizzes/{quiz_id}?attempt=: AI-written questions, checked by the
 * API; answers stay there. */
export type Quiz = {
  id: string;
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

/** GET …/skills/{skill_id}/quizzes: the step's level quiz (one), each as its first attempt. */
export type QuizList = { items: Quiz[] };

/** POST …/quizzes/{quiz_id}/attempts: the answers, question id → option id. */
export type QuizAnswers = { answers: Record<string, string> };

/** The API's score and the level it gives: one level per right answer, at least 1. */
export type QuizResult = {
  correct: number;
  total: number;
  suggestedLevel: number;
  text: string;
  items: { questionId: string; correct: boolean; rightOptionId: string; explanation: string }[];
};
