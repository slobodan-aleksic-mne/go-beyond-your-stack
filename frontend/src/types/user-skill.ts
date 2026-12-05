import type { SkillSource } from "./skill";

/** What the user sends to record a skill they have. Level 1–5, years 0–60 (validated by the API). */
export type UserSkillInput = {
  skillId: string;
  level: number;
  years: number;
};

export type UserSkill = UserSkillInput & {
  name: string;
  source: SkillSource;
};
