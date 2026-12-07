import type { SkillOption } from "@/types";

/** A skill's key in lists and forms: its id, or its name for a custom one (no id until saved). */
export const skillKey = ({ skillId, name }: Pick<SkillOption, "skillId" | "name">) =>
  skillId ?? `custom-${name.toLowerCase()}`;
