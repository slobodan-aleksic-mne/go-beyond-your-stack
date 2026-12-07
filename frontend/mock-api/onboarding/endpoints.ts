import { ApiError } from "@/api/client";
import { mockRead, mockWrite } from "../core/mode";
import { searchAllSkills } from "../core/skillSearch";
import { emptyScenario, replaceScenario, scenario, switchUser } from "../core/scenario";
import type {
  CurrentUser,
  OnboardingCheck,
  OnboardingDraft,
  OnboardingOptions,
  SkillOption,
  StackOption,
} from "@/types";

import options from "./mocks/options.json";
import { cvSummary, draftExperience } from "./cv";
import { validateDraft } from "./mocks/validate";
import { signedInId } from "./session";
import { goalOf } from "../core/goalOf";
import { stackOptionsFor } from "../core/goalStacks";
import { goalStackLabel, homeStackOf } from "../core/homeStack";
import { withParents } from "../core/parents";

// Mock-backed until the Rust API exists; each function names the endpoint it stands in for.
const catalog: SkillOption[] = options.catalog;
const byId = new Map(catalog.map((s) => [s.skillId, s]));
const stacksByHome = options.goalStacksByHome as Partial<Record<string, StackOption[]>>;

/** GET /api/me: the demo user, or null on a first visit. */
export function fetchMe(): Promise<CurrentUser | null> {
  return mockRead(() => {
    const id = signedInId();
    const u = scenario().user;
    return id && u
      ? { userId: id, displayName: u.name, homeStack: homeStackOf(u.homeStack) }
      : null;
  }, 80);
}

/** GET /api/onboarding/options */
export function fetchOptions(): Promise<OnboardingOptions> {
  const { projectExamples, minSkills } = options;
  return mockRead(() => ({ projectExamples, minSkills }));
}

function goalSummary(draft: OnboardingDraft): string {
  const g = draft.goal;
  if (!g) return "";
  if (g.type === "stack") return `New stack · ${goalStackLabel(g.stackId)}`;
  if (g.type === "role") return `Role · ${g.roleId} · ${goalStackLabel(g.stackId ?? "")}`;
  return `Project · ${g.description.trim()}`;
}

/** POST /api/onboarding/check: the API's validation of the draft, step by step. */
export function checkDraft(draft: OnboardingDraft): Promise<OnboardingCheck> {
  return mockRead(() => {
    const goalStacks = stackOptionsFor(homeStackOf(draft.homeStack), stacksByHome);
    const skillIds = draft.skills.map((s) => s.skillId);
    const g = draft.goal;
    const errors = validateDraft(draft, options.minSkills);
    if (g?.type === "stack" && !goalStacks.some((s) => s.id === g.stackId))
      errors.goal = "Pick a stack from the list for your home stack.";
    const skillsOk = !Object.keys(errors).some((k) => k === "skills" || k.includes(":"));
    const valid = {
      name: !errors.name,
      home: !errors.homeStack,
      skills: skillsOk,
      goal: !errors.goal,
    };
    const summaries = {
      name: draft.name.trim(),
      home: draft.homeStack || "No home stack yet · starting fresh",
      skills:
        (draft.skills.map((s) => `${s.name} ${s.level} (${s.years} y)`).join(" · ") ||
          "No skills yet · add them later on Profile") + cvSummary(draft),
      goal: goalSummary(draft),
    };
    const steps = (["name", "home", "skills", "goal"] as const).map((id) => ({
      id,
      done: valid[id] && draft.confirmed.includes(id),
      summary: summaries[id],
    }));
    const doneCount = steps.filter((s) => s.done).length;
    const target = g?.type === "stack" ? goalStackLabel(g.stackId) : goalSummary(draft);
    return {
      steps,
      doneCount,
      percent: options.progress[doneCount] ?? 0,
      canAnalyze: doneCount === 4,
      readyText:
        doneCount === 4
          ? `Ready. ${summaries.name}, ${draft.homeStack || "starting fresh"} to ${target}.`
          : "Finish all steps to see your gap.",
      goalType: g?.type ?? null,
      errors,
      addedText: `${draft.skills.length} added`,
      goalStacks,
      quickAdd: options.quickAdd
        .filter((id) => !skillIds.includes(id))
        .flatMap((id) => byId.get(id) ?? []),
    };
  }, 60);
}

/** GET /api/onboarding/skills?q=&exclude=: the shared skill search, minus the skills picked. */
export function searchSkills(query: string, exclude: string[]): Promise<SkillOption[]> {
  return mockRead(() => searchAllSkills(query, { exclude: new Set(exclude) }), 120);
}

/** POST /api/users: user, skills and goal in one transaction. */
export function createUser(draft: OnboardingDraft): Promise<CurrentUser> {
  return mockWrite(() => {
    const errors = validateDraft(draft, options.minSkills);
    if (Object.keys(errors).length)
      throw new ApiError(422, "Check the highlighted fields.", errors);
    const g = draft.goal;
    if (!g) throw new ApiError(422, "Choose a goal.", { goal: "Choose a goal." });
    const { goal, goalMeta } = goalOf(g);
    // A new profile next to the saved ones: no accounts, so nothing is replaced.
    const userId = `user-${crypto.randomUUID()}`;
    switchUser(userId);
    replaceScenario({
      ...emptyScenario,
      user: { name: draft.name.trim(), homeStack: homeStackOf(draft.homeStack) },
      goal,
      goalMeta,
      projectText: g.type === "project" ? g.description.trim() : "",
      skills: withParents(
        draft.skills.map((s) => ({
          ...s,
          category: byId.get(s.skillId)?.category ?? "Custom",
          source: "profile" as const,
        })),
      ),
      experience: draftExperience(draft),
    });
    return { userId, displayName: draft.name.trim(), homeStack: homeStackOf(draft.homeStack) };
  });
}
