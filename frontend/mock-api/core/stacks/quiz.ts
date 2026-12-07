// Mock only. The level quiz the LLM writes for a step when AI assistance is on. The questions
// come from the step's own data (what it builds on, its kind, its exercise), so the API can check
// every answer itself; the model never scores. The Rust API stores each quiz with its answers.
import type { Quiz, QuizResult } from "@/types";

import { llmMode } from "../mode";
import { findStep } from "./edits";
import bankJson from "./quiz-bank.json";

type BankItem = { q: string; right: string; wrong: string[]; why: string };
/** Real concept questions for the common steps ("What does ? do on a Result?"), as the LLM
 * would write them; steps without any get questions from their own data. */
const BANK = bankJson as Record<string, BankItem[]>;

type Question = Quiz["questions"][number] & { right: string; explanation: string };

const KINDS = ["Language", "Framework", "Testing", "Tooling", "Database", "DevOps", "Frontend"];
const WRONG_WORK = [
  "Memorise the full API reference first",
  "Rewrite the whole project in the new stack",
  "Skip the tests until the end",
];

/** A fixed order per question, so the same quiz reads the same way on every load. */
function ordered(id: string, texts: string[]) {
  const seed = [...id].reduce((h, c) => h + c.charCodeAt(0), 0);
  return texts
    .map((text, i) => ({ id: `${id}-o${i}`, text, rank: (i * 7 + seed) % 11 }))
    .sort((a, b) => a.rank - b.rank)
    .map(({ id: oid, text }) => ({ id: oid, text }));
}

function question(
  id: string,
  level: number,
  text: string,
  right: string,
  wrong: string[],
  why: string,
): Question {
  const options = ordered(id, [right, ...wrong.slice(0, 3)]);
  const rightId = options.find((o) => o.text === right)?.id ?? "";
  return { id, level, text, options, right: rightId, explanation: why };
}

/** Five questions, each one level harder (1 basics … 5 expert), with their answers kept in the
 * API; null for an unknown step. Real concept questions where there are some, else a ladder
 * built from the step's own data. */
export function quizQuestions(skillId: string): Question[] | null {
  const found = findStep(skillId);
  const s = found?.step.skill;
  if (!found || !s) return null;
  const bank = BANK[s.id];
  if (bank?.length === 5)
    return bank.map((b, i) => question(`${s.id}-q${i + 1}`, i + 1, b.q, b.right, b.wrong, b.why));
  const others = found.spec.skills.filter((x) => x.id !== s.id && !s.needs.includes(x.id));
  const needs = s.needs.flatMap((id) => found.spec.skills.find((x) => x.id === id)?.short ?? []);
  const kind = KINDS.find((k) => s.category.toLowerCase().includes(k.toLowerCase()));
  const items = s.exercise.items;
  return [
    question(
      `${s.id}-q1`,
      1,
      `What kind of skill is ${s.short}?`,
      kind ?? s.category,
      KINDS.filter((k) => k !== kind),
      `${s.short} is listed under ${s.category} in the skill graph.`,
    ),
    needs[0]
      ? question(
          `${s.id}-q2`,
          2,
          `Which skill does ${s.short} build on?`,
          needs[0],
          [...others.map((o) => o.short), found.spec.capstone.name],
          `${s.short} builds on ${needs.join(" and ")}, so it comes after it on your path.`,
        )
      : question(
          `${s.id}-q2`,
          2,
          `Which goal is ${s.short} a step of?`,
          found.spec.target,
          ["A design system", "A data warehouse", "A mobile game"],
          `${s.short} is a step of your ${found.spec.target} path.`,
        ),
    question(
      `${s.id}-q3`,
      3,
      `Which of these is part of the ${s.short} exercise?`,
      items[0] ?? s.exercise.prompt,
      WRONG_WORK,
      `The exercise asks: ${s.exercise.prompt}`,
    ),
    question(
      `${s.id}-q4`,
      4,
      `Which shows you can use ${s.short} at level ${s.target}?`,
      items.at(-1) ?? s.exercise.prompt,
      [
        "You read the whole reference",
        "You watched one video about it",
        "You copied an example without running it",
      ],
      `Level ${s.target} means the exercise works: ${items.join("; ")}.`,
    ),
    question(
      `${s.id}-q5`,
      5,
      `You reached the target in ${s.short}. What comes next?`,
      "Use it in a real feature and learn the rest when a project needs it",
      [
        "Learn every option before moving on",
        "Rewrite the project around it",
        "Drop the tests to go faster",
      ],
      "Depth comes from using it in real work, one need at a time.",
    ),
  ];
}

/** A fixed shuffle per attempt: a retry moves the options, so the right answer is never where
 * it was. Ids stay, so scoring is unchanged. */
function shuffled<T>(items: T[], seed: number): T[] {
  return items
    .map((x, i) => ({ x, rank: (i * 7919 + seed * 104729) % 97 }))
    .sort((a, b) => a.rank - b.rank)
    .map((r) => r.x);
}

/** GET …/quiz?attempt=n: the questions without their answers; attempt 1 is the stored order. */
/** A step has one level quiz; its id is the same for every step. */
export const QUIZ_ID = "level";

export function quizOf(skillId: string, attempt = 1): Quiz | null {
  const qs = quizQuestions(skillId);
  if (!qs) return null;
  // The questions keep their order (each one level harder); only the options move.
  const order = qs;
  return {
    id: QUIZ_ID,
    skillId,
    source: "ai",
    questions: order.map(({ id, level, text, options }, i) => ({
      id,
      level,
      text,
      options: attempt > 1 ? shuffled(options, attempt + i + 1) : options,
    })),
  };
}

/** POST …/quiz: the score and the level it gives: one level per right answer (the questions go
 * from level 1 to 5), never below 1. With the AI up, this is the level the dialog saves. */
export function scoreQuiz(skillId: string, answers: Record<string, string>): QuizResult | null {
  const qs = quizQuestions(skillId);
  if (!qs) return null;
  const items = qs.map((q) => ({
    questionId: q.id,
    correct: answers[q.id] === q.right,
    rightOptionId: q.right,
    explanation: q.explanation,
  }));
  const correct = items.filter((i) => i.correct).length;
  const suggestedLevel = Math.max(1, correct);
  const text =
    correct === qs.length
      ? `${correct} of ${qs.length} right: level ${suggestedLevel}, expert.`
      : `${correct} of ${qs.length} right: your level is ${suggestedLevel}. Save it, or read the explanations and try again.`;
  return { correct, total: qs.length, suggestedLevel, text, items };
}

/** The level dialog's quiz line: offered when the AI is on and the step has questions. */
export function quizOffer(skillId: string): { available: boolean; text: string } {
  const n = quizQuestions(skillId)?.length ?? 0;
  if (!n) return { available: false, text: "Pick the level that feels right." };
  if (llmMode() === "failing")
    return {
      available: false,
      text: "The AI quiz is unavailable right now, so pick your level yourself.",
    };
  return {
    available: true,
    text: `Answer ${n} questions written by the AI, each one level harder; your score sets your level from 1 to 5.`,
  };
}
