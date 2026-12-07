// Mock only, deleted with mock-api/. The AI's extras for a step: "explain more" answers and the
// level quiz. With AI assistance off (or the LLM failing) they answer 503 with a plain reason,
// which the page shows in place; the template note and picking a level by hand still work.
import { ApiError } from "@/api/client";
import type { ExplainKind, QuizAnswers } from "@/types";

import { llmMode, mockRead, mockWrite } from "../core/mode";
import { explainAnswer } from "../core/stacks/lesson";
import { QUIZ_ID, quizOf, quizQuestions, scoreQuiz } from "../core/stacks/quiz";
import { created, route } from "../route";

const OFF = "AI assistance is off, so this part is not available. Everything else works as usual.";
const KINDS: ExplainKind[] = ["home", "example", "mistakes"];

function needAi() {
  if (llmMode() === "failing") throw new ApiError(503, OFF);
}

/** POST …/explain {kind}: one LLM call, cached per step and kind in the API. */
function explain(skillId: string, body: unknown) {
  return mockWrite(() => {
    const kind = (body as { kind?: ExplainKind } | null)?.kind;
    if (!kind || !KINDS.includes(kind)) throw new ApiError(422, "Pick one of the explain actions.");
    needAi();
    const answer = explainAnswer(skillId, kind);
    if (!answer) throw new ApiError(404, "This step has no AI explanations.");
    return answer;
  }, 900);
}

/** GET …/quiz: written once per step by the AI and cached; 503 when the AI is off. */
function fetchQuiz(skillId: string, attempt: number) {
  return mockRead(() => {
    needAi();
    const quiz = quizOf(skillId, attempt);
    if (!quiz) throw new ApiError(404, "This step has no quiz.");
    return quiz;
  }, 900);
}

/** POST …/quiz {answers}: the API scores it; every question needs a known option. */
function answerQuiz(skillId: string, body: unknown) {
  return mockWrite(() => {
    const answers = (body as Partial<QuizAnswers> | null)?.answers ?? {};
    const qs = quizQuestions(skillId);
    if (!qs) throw new ApiError(404, "This step has no quiz.");
    const valid = qs.every((q) => q.options.some((o) => o.id === answers[q.id]));
    if (!valid) throw new ApiError(422, "Answer every question first.");
    return scoreQuiz(skillId, answers);
  });
}

const known = (quizId: string | undefined) => {
  if (quizId !== QUIZ_ID) throw new ApiError(404, "There is no such quiz.");
};

export const stepAiRoutes = [
  created("/v1/users/:id/skills/:skill/explanations", ({ params, body }) =>
    explain(params.skill ?? "", body),
  ),
  route("get", "/v1/users/:id/skills/:skill/quizzes", ({ params }) =>
    fetchQuiz(params.skill ?? "", 1).then((q) => ({ items: [q] })),
  ),
  route("get", "/v1/users/:id/skills/:skill/quizzes/:quiz", ({ params, query }) => {
    known(params.quiz);
    return fetchQuiz(params.skill ?? "", Math.max(1, Number(query.attempt) || 1));
  }),
  created("/v1/users/:id/skills/:skill/quizzes/:quiz/attempts", ({ params, body }) => {
    known(params.quiz);
    return answerQuiz(params.skill ?? "", body);
  }),
];
