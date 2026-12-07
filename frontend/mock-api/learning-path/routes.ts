// Mock only, deleted with mock-api/. The path endpoints.
import { ApiError } from "@/api/client";
import type { Path, PathView, StepContent } from "@/types";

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

/** GET …/paths/{path_id}: the active version (404 before one is generated). */
function fetchPath(): Promise<Path> {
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
    return {
      ...path,
      id: s.variant,
      changeNote,
      ...(llmMode() === "failing" && { notesSource: "template" }),
    };
  }, 300);
}

/** The note's first sentence, for Path's one-line hint (the API shortens; React only shows). */
const hintOf = (text: string) => {
  const first = /^.*?[.!?](\s|$)/.exec(text)?.[0]?.trim() ?? text;
  return first.length > 160 ? `${first.slice(0, 159)}…` : first;
};

/** GET …/skills/{skill_id}/contents (its one item): cached AI notes, or the template when the AI fails. */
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
  // The mock keeps one path per goal: its id is the active one (badges use the same ids).
  route("get", "/v1/users/:id/paths", () =>
    fetchPath()
      .then((p) => ({ items: [{ id: p.id, versionNumber: p.versionNumber, isActive: true }] }))
      .catch(() => ({ items: [] })),
  ),
  route("get", "/v1/users/:id/paths/:path", () => fetchPath()),
  route("get", "/v1/users/:id/skills/:skill/contents", ({ params }) =>
    fetchContent(params.skill ?? "").then((c) => ({ items: [c] })),
  ),
];
