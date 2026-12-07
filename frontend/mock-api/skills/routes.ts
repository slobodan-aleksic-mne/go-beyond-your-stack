// Mock only, deleted with mock-api/. The profile skill endpoints.
import { ApiError } from "@/api/client";
import type { SkillCreate, SkillEdit, SkillFilter, SkillOption, UserSkill } from "@/types";

import { mockRead, mockWrite } from "../core/mode";
import { searchAllSkills } from "../core/skillSearch";
import { scenario, updateScenario } from "../core/scenario";
import { experienceYears } from "../core/skillYears";
import { created, route } from "../route";
import { onePage } from "../optionPage";
import { searchGapSkills } from "../gap-analysis/search";
import { withParents, descendantsIn } from "../core/parents";
import { fetchUserSkills } from "./read";
import { sortOf } from "./sort";

/** GET …/skill-options?q=: the shared skill search, minus what the user has. */
function searchSkills(query: string): Promise<SkillOption[]> {
  return mockRead(() => {
    const owned = new Set(scenario().skills.map((s) => s.skillId));
    const taken = new Map([...owned].map((id) => [id, "You have it"]));
    return searchAllSkills(query, { have: owned, taken });
  }, 120);
}

/** The API's validation: level 1–5, years 0–60 (422 with a message per field). */
function validate(edit: SkillEdit): void {
  const fields: Record<string, string> = {};
  if (edit.years !== null && (!Number.isInteger(edit.years) || edit.years < 0 || edit.years > 60))
    fields.years = "Enter a number from 0 to 60.";
  if (!Number.isInteger(edit.level) || edit.level < 1 || edit.level > 5)
    fields.level = "Pick a level from 1 to 5.";
  if (Object.keys(fields).length) throw new ApiError(422, "Check the highlighted fields.", fields);
}

/** POST /api/v1/users/{user_id}/skills: a graph skill or a custom one, with level and years (422). */
function addSkill(skill: SkillCreate): Promise<void> {
  return mockWrite(() => {
    validate(skill);
    if (scenario().skills.some((x) => x.skillId === skill.skillId))
      throw new ApiError(409, `${skill.name} is already on your profile.`);
    // Its missing parents come with it, each with its own years and level (Python for Django).
    const parents = (skill.parents ?? []).filter(
      (p) => !scenario().skills.some((x) => x.skillId === p.skillId),
    );
    parents.forEach(validate);
    const rows = [...parents, skill].map((x): UserSkill => ({
      skillId: x.skillId,
      name: x.name.trim().slice(0, 80),
      category: x.category,
      years: x.years,
      level: x.level,
      source: "profile",
    }));
    updateScenario({ skills: withParents([...scenario().skills, ...rows]) });
  });
}

/** PATCH /api/v1/users/{user_id}/skills/{skill_id}: level, and years unless roles or projects give them. */
function updateSkill(edit: SkillEdit): Promise<void> {
  return mockWrite(() => {
    validate(edit);
    const s = scenario();
    const linked = experienceYears(edit.skillId) !== null;
    if (s.skills.some((x) => x.skillId === edit.skillId)) {
      updateScenario({
        skills: s.skills.map((x) =>
          x.skillId !== edit.skillId
            ? x
            : // A linked skill's years come from experience; only the level is the user's here.
              { ...x, level: edit.level, years: linked ? x.years : edit.years },
        ),
      });
    } else {
      updateScenario({ learnedLevels: { ...s.learnedLevels, [edit.skillId]: edit.level } });
    }
  });
}

/** DELETE /api/v1/users/{user_id}/skills/{skill_id}: the skill and every skill that builds on it. */
function removeSkill(skillId: string): Promise<void> {
  return mockWrite(() => {
    const skills = scenario().skills;
    const gone = new Set([
      skillId,
      ...descendantsIn(
        skillId,
        skills.map((x) => x.skillId),
      ),
    ]);
    updateScenario({ skills: skills.filter((x) => !gone.has(x.skillId)) });
  });
}

/** A learned skill's level from the level dialog: a separate, optional write; never lower. */
function setLevel(skillId: string, level: number): Promise<void> {
  return mockWrite(() => {
    const s = scenario();
    if (!Number.isInteger(level) || level < 1 || level > 5)
      throw new ApiError(422, "Pick a level from 1 to 5.", { level: "Pick a level from 1 to 5." });
    if (level <= (s.learnedLevels[skillId] ?? 0)) return;
    updateScenario({ learnedLevels: { ...s.learnedLevels, [skillId]: level } });
  });
}

const skill = (params: Record<string, string>) => params.skill ?? "";
/** Every skill write answers with the updated list (removing one can remove its children). */
const list = () => fetchUserSkills("all", sortOf(undefined));

export const skillRoutes = [
  route("get", "/v1/users/:id/skills", ({ query }) =>
    fetchUserSkills((query.filter ?? "all") as SkillFilter, sortOf(query.sort)),
  ),
  // The skills the user can add, searched (graph and custom, with their parent chains).
  route("get", "/v1/users/:id/skill-options", ({ query }) =>
    query.for
      ? searchGapSkills(query.q ?? "").then(onePage)
      : searchSkills(query.q ?? "").then(onePage),
  ),
  created("/v1/users/:id/skills", ({ body }) => addSkill(body as SkillCreate).then(list)),
  // Years and level from Profile ({ years, level }), or a learned skill's level ({ level }).
  route("patch", "/v1/users/:id/skills/:skill", ({ params, body }) => {
    const edit = body as Partial<SkillEdit>;
    const write =
      edit.years === undefined
        ? setLevel(skill(params), edit.level as number)
        : updateSkill({ ...(edit as SkillEdit), skillId: skill(params) });
    return write.then(list);
  }),
  route("delete", "/v1/users/:id/skills/:skill", ({ params }) =>
    removeSkill(skill(params)).then(list),
  ),
];
