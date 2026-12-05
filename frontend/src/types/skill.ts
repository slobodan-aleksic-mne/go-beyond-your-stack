/** Where a skill comes from: the seeded graph, the user, or an approved AI suggestion. */
export type SkillSource = "graph" | "custom" | "ai";

export type SkillCreate = {
  name: string;
  parentId: string | null;
};

export type Skill = SkillCreate & {
  id: string;
  source: SkillSource;
};

export type SkillUpdate = Partial<SkillCreate>;
