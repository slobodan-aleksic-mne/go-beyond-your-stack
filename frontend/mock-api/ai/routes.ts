// Mock only, deleted with mock-api/. The AI status for the header chip and the AI assistance
// switch. Off makes every LLM call fail as in an outage, so each AI spot shows its fallback.
import type { AiStatus } from "@/types";

import { aiOff, llmMode, mockRead, setAiOff } from "../core/mode";
import { route } from "../route";
import health from "./mocks/health.json";

/** GET /api/health */
function fetchHealth(): Promise<AiStatus> {
  return mockRead(
    (): AiStatus =>
      aiOff()
        ? { status: "unavailable", label: "AI off", enabled: false }
        : { ...(health[llmMode()] as Omit<AiStatus, "enabled">), enabled: true },
    80,
  );
}

export const aiRoutes = [
  route("get", "/health", () => fetchHealth()),
  route("put", "/ai", ({ body }) => {
    setAiOff(!(body as { enabled?: boolean }).enabled);
    return fetchHealth();
  }),
];
