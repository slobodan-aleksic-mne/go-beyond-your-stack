// Mock only, deleted with mock-api/. GET /api/health: the API is up, and whether the LLM provider
// answers (?llm=failing). The AI assistance switch is the user's ai-assistance setting.
import type { Health } from "@/types";

import { mockRead, providerMode } from "../core/mode";
import { route } from "../route";

export const aiRoutes = [
  route("get", "/health", () =>
    mockRead(
      (): Health => ({ status: "ok", ai: providerMode() === "ok" ? "online" : "unavailable" }),
      80,
    ),
  ),
];
