import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { ApiError } from "@/api/client";
import { keys } from "@/api/keys";
import type { Skill, SkillCreate, UserSkill, UserSkillInput } from "@/types";

import skillsMock from "./mocks/skills.json";
import userSkillsMock from "./mocks/user-skills.json";

// Mock state: persists until reload. Each function keeps the signature of its real endpoint.
let catalogState = structuredClone(skillsMock) as Skill[];
let userSkillsState = structuredClone(userSkillsMock) as UserSkill[];

/** GET /api/skills?q={query} — mock only: stands in for the server's alias and name search. */
export async function searchSkills(query: string): Promise<Skill[]> {
  const q = query.trim().toLowerCase();
  return catalogState.filter((skill) => skill.name.toLowerCase().includes(q));
}

/** POST /api/skills — a custom skill, stored in the database next to the graph. */
export async function createCustomSkill(input: SkillCreate): Promise<Skill> {
  const skill: Skill = { ...input, id: crypto.randomUUID(), source: "custom" };
  catalogState = [...catalogState, skill];
  return skill;
}

/** GET /api/users/{userId}/skills */
export async function getUserSkills(_userId: string): Promise<UserSkill[]> {
  return userSkillsState;
}

/** PUT /api/users/{userId}/skills/{skillId} — add a skill or change its level and years. */
export async function upsertUserSkill(_userId: string, input: UserSkillInput): Promise<UserSkill> {
  // Mock of the API's 422 response; the real rule lives in Rust.
  if (!Number.isInteger(input.level) || input.level < 1 || input.level > 5) {
    throw new ApiError(422, "Level must be a whole number from 1 to 5.");
  }
  if (!Number.isInteger(input.years) || input.years < 0 || input.years > 60) {
    throw new ApiError(422, "Years must be a whole number from 0 to 60.");
  }
  const skill = catalogState.find((s) => s.id === input.skillId);
  if (!skill) throw new ApiError(404, "Skill not found");
  const saved: UserSkill = { ...input, name: skill.name, source: skill.source };
  const exists = userSkillsState.some((s) => s.skillId === input.skillId);
  userSkillsState = exists
    ? userSkillsState.map((s) => (s.skillId === input.skillId ? saved : s))
    : [...userSkillsState, saved];
  return saved;
}

/** DELETE /api/users/{userId}/skills/{skillId} */
export async function removeUserSkill(_userId: string, skillId: string): Promise<void> {
  userSkillsState = userSkillsState.filter((s) => s.skillId !== skillId);
}

export function useSkillSearch(query: string) {
  return useQuery({
    queryKey: keys.skillSearch(query),
    queryFn: () => searchSkills(query),
    enabled: query.trim().length > 0,
  });
}

export function useCreateCustomSkill() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (input: SkillCreate) => createCustomSkill(input),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["skill-search"] }),
  });
}

export function useUserSkills(userId: string) {
  return useQuery({ queryKey: keys.userSkills(userId), queryFn: () => getUserSkills(userId) });
}

/** A level change can close a gap or finish a step, so gap and path reload too. */
function useInvalidateSkillData(userId: string) {
  const qc = useQueryClient();
  return () => {
    for (const key of [keys.userSkills, keys.gap, keys.path]) {
      void qc.invalidateQueries({ queryKey: key(userId) });
    }
  };
}

export function useUpsertUserSkill(userId: string) {
  const invalidate = useInvalidateSkillData(userId);
  return useMutation({
    mutationFn: (input: UserSkillInput) => upsertUserSkill(userId, input),
    onSuccess: invalidate,
  });
}

export function useRemoveUserSkill(userId: string) {
  const invalidate = useInvalidateSkillData(userId);
  return useMutation({
    mutationFn: (skillId: string) => removeUserSkill(userId, skillId),
    onSuccess: invalidate,
  });
}
