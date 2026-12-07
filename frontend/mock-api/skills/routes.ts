// Mock only, deleted with mock-api/. The profile skill endpoints.
import { ApiError } from "@/api/client";
import type { SkillCreate, SkillEdit, SkillFilter, SkillOption, UserSkill } from "@/types";

import { mockRead, mockWrite } from "../core/mode";
import { searchAllSkills } from "../core/skillSearch";
import { scenario, updateScenario } from "../core/scenario";
import { experienceYears } from "../core/skillYears";
import { route } from "../route";
import { withParents, descendantsIn } from "../core/parents";
import { fetchUserSkills } from "./read";
import { sortOf } from "./sort";

/** GET …/skills/search?q=: the shared skill search, minus what the user has. */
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

/** POST /api/users/{id}/skills: a graph skill or a custom one, with level and years (422). */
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

/** PUT /api/users/{id}/skills/{skill}: level, and years unless roles or projects give them. */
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

/** DELETE /api/users/{id}/skills/{skill}: the skill and every skill that builds on it. */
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

const skill = (params: Record<string, string>) => params.skill ?? "";

export const skillRoutes = [
  route("get", "/users/:id/skills", ({ query }) =>
    fetchUserSkills((query.filter ?? "all") as SkillFilter, sortOf(query.sort)),
  ),
  route("get", "/users/:id/skills/search", ({ query }) => searchSkills(query.q ?? "")),
  route("post", "/users/:id/skills", ({ body }) => addSkill(body as SkillCreate)),
  route("put", "/users/:id/skills/:skill", ({ params, body }) =>
    updateSkill({ ...(body as SkillEdit), skillId: skill(params) }),
  ),
  route("delete", "/users/:id/skills/:skill", ({ params }) => removeSkill(skill(params))),
];
