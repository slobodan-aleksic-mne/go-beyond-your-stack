// Mock only, deleted with mock-api/. Every mock endpoint, mounted under /api by server.ts.
import { aiRoutes } from "./ai/routes";
import { experienceRoutes } from "./experience/routes";
import { gapRoutes } from "./gap-analysis/routes";
import { stepAiRoutes } from "./learning-path/ai";
import { pathRoutes } from "./learning-path/routes";
import { onboardingRoutes } from "./onboarding/routes";
import { profileRoutes } from "./profile/routes";
import { progressRoutes } from "./progress/routes";
import { scheduleRoutes } from "./schedule/routes";
import type { Route } from "./route";
import { skillRoutes } from "./skills/routes";

export const routes: Route[] = [
  ...onboardingRoutes,
  ...profileRoutes,
  ...skillRoutes,
  ...experienceRoutes,
  ...gapRoutes,
  ...pathRoutes,
  ...stepAiRoutes,
  ...progressRoutes,
  ...scheduleRoutes,
  ...aiRoutes,
];
