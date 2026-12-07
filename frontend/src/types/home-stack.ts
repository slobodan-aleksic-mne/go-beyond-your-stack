/** GET /api/v1/home-stacks/{stack_id}: the chosen home stack, shown under the picker. */
export type HomeStackCard = {
  label: string;
  /** "Language", or e.g. "Framework on Python". */
  kind: string;
  description: string;
  /** The tiers row for its language, e.g. "Close: TypeScript, PHP · Medium: … · Far: …". */
  summary: string;
  /** The skills it stands for, language first (Python, then Django); each joins the profile, with
   * the API's starting years and level until the user changes them. */
  skills: { skillId: string; name: string; years: number; level: number }[];
};
