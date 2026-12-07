// Mock only, deleted with mock-api/. The progress routes, and the level write it owns.
import { ApiError } from "@/api/client";

import { mockWrite } from "../core/mode";
import { scenario, updateScenario } from "../core/scenario";
import { route } from "../route";
import { setHomeStack } from "./homeOffer";
import { fetchJourney } from "./journey";
import { fetchProgress } from "./read";
import { fetchChecklist, markDone, seePathChange, toggleItem } from "./steps";

/** PUT /api/users/{id}/skills/{skill}/level: a separate, optional write; levels never go down. */
function setLevel(skillId: string, level: number): Promise<void> {
  return mockWrite(() => {
    const s = scenario();
    if (!Number.isInteger(level) || level < 1 || level > 5)
      throw new ApiError(422, "Pick a level from 1 to 5.");
    if (level <= (s.learnedLevels[skillId] ?? 0)) return;
    updateScenario({ learnedLevels: { ...s.learnedLevels, [skillId]: level } });
  });
}

const skill = (params: Record<string, string>) => params.skill ?? "";

export const progressRoutes = [
  route("put", "/users/:id/home-stack", ({ body }) =>
    setHomeStack((body as { homeStack: string }).homeStack ?? ""),
  ),
  route("get", "/users/:id/progress", () => fetchProgress()),
  route("get", "/users/:id/journey", () => fetchJourney()),
  route("put", "/users/:id/skills/:skill/level", ({ params, body }) =>
    setLevel(skill(params), (body as { level: number }).level),
  ),
  route("post", "/users/:id/progress/steps/:skill/done", ({ params }) => markDone(skill(params))),
  route("post", "/users/:id/progress/path-change/seen", () => seePathChange()),
  route("get", "/users/:id/progress/steps/:skill/checklist", ({ params }) =>
    fetchChecklist(skill(params)),
  ),
  route("put", "/users/:id/progress/steps/:skill/checklist/:item", ({ params }) =>
    toggleItem({ skillId: skill(params), index: Number(params.item) }),
  ),
];
