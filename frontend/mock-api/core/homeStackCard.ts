// Mock only. GET /api/v1/home-stacks/{stack_id}: the chosen home stack's card, shown under the
// picker like the chosen goal stack's: what it is, its language's distances, its skills.
import { ApiError } from "@/api/client";
import type { Distance, HomeStackCard } from "@/types";

import { chainOf } from "./homeChains";
import { homeStackOf } from "./homeStack";
import tiers from "./stack-tiers.json";

const TIERS = tiers as Record<string, Record<Distance, string[]>>;

export function homeStackCard(raw: string): HomeStackCard {
  const label = homeStackOf(raw);
  const chain = label ? chainOf(label) : undefined;
  if (!chain) throw new ApiError(422, "Pick a home stack from the list.");
  const names = label.split(" / ");
  const root = names[0] ?? label;
  const parent = names[names.length - 2];
  const t = TIERS[chain.row];
  const row = (d: Distance, name: string) => `${name}: ${t?.[d].join(", ") || "—"}`;
  return {
    label,
    kind: parent ? `Framework on ${parent}` : "Language",
    description: parent
      ? `You know ${names.slice(1).join(" and ")} on ${root}. Every goal is measured from ${root}; the framework carries over to goals with similar ones.`
      : `The language you know best. Every goal is measured from ${root}.`,
    summary: [row("close", "Close"), row("medium", "Medium"), row("far", "Far")].join(" · "),
    // One year at level 3 to start with; the user changes them on the card.
    skills: chain.ids.map((skillId, i) => ({
      skillId,
      name: names[i] ?? skillId,
      years: 1,
      level: 3,
    })),
  };
}
