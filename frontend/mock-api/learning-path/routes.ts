// Mock only, deleted with mock-api/. The path endpoints.
import { ApiError } from "@/api/client";
import type { PathView, StepContent } from "@/types";

import { llmMode, mockRead, snapshot } from "../core/mode";
import { pathKey, scenario } from "../core/scenario";
import { stackContent } from "../core/stacks/content";
import { stackPathNow } from "../core/stacks/session";
import { route } from "../route";
import contents from "./mocks/content.json";
import paths from "./mocks/paths.json";

const byPath = paths as unknown as Record<string, Omit<PathView, "timeline">>;
const byContent = contents as unknown as Record<string, Omit<StepContent, "lesson" | "explain">>;
const NO_PATH = "No learning path yet. Review your gap, then generate the path.";

/** GET /api/users/{id}/path: the active version (404 before one is generated). */
function fetchPath(): Promise<PathView> {
  return mockRead(() => {
    if (!scenario().pathGenerated) throw new ApiError(404, NO_PATH);
    const s = scenario();
    const path = stackPathNow() ?? {
      timeline: [],
      ...snapshot(byPath, pathKey()),
      changeNote: null,
    };
    const changeNote = s.pathChangeUnseen
      ? `Your path changed just now: version ${path.versionNumber - 1} → ${path.versionNumber}.`
      : null;
    return { ...path, changeNote, ...(llmMode() === "failing" && { notesSource: "template" }) };
  }, 300);
}

/** The note's first sentence, for Path's one-line hint (the API shortens; React only shows). */
const hintOf = (text: string) => {
  const first = /^.*?[.!?](\s|$)/.exec(text)?.[0]?.trim() ?? text;
  return first.length > 160 ? `${first.slice(0, 159)}…` : first;
};

/** GET …/path/steps/{skill}/content: cached AI notes, or the template when the AI fails. */
function fetchContent(skillId: string): Promise<StepContent> {
  return mockRead(() => {
    const c = stackContent(skillId, llmMode()) ?? snapshot(byContent, `${skillId}:${llmMode()}`);
    // Ana's scripted snapshots have no lesson: their note stands alone, as with the AI off.
    return {
      lesson: null,
      explain: [],
      ...c,
      transfer: { ...c.transfer, hint: hintOf(c.transfer.text) },
    };
  }, 600);
}

export const pathRoutes = [
  route("get", "/users/:id/path", () => fetchPath()),
  route("get", "/users/:id/path/steps/:skill/content", ({ params }) =>
    fetchContent(params.skill ?? ""),
  ),
];
