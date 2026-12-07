// Mock only. GET /api/v1/users/{user_id}/paths/{path_id}/badges: the badges of one path the user earned badges on
// (the active one or a saved one), as Progress listed them, for the profile's badge dialog.
import { ApiError } from "@/api/client";
import type { Badge, PathBadges } from "@/types";

import { mockRead } from "../core/mode";
import { earnedKeys } from "../core/paths";
import { stackBadges } from "../core/stacks/badges";
import { parsePathKey } from "../core/stacks/edits";
import { stepsOf } from "../core/stacks/spec";
import data from "./mocks/profile.json";

const earnedByPath = data.earned as Partial<Record<string, string[]>>;
const DEMO_TITLE = "Elixir / Phoenix";

/** A demo (Elixir) path's earned badges: their titles are all the snapshots keep. */
const demoBadge = (title: string): Badge => ({
  id: title,
  title,
  description: "Earned on this path",
  progress: "1/1",
  earned: true,
  isNew: false,
});

export function fetchPathBadges(path: string): Promise<PathBadges> {
  return mockRead(() => {
    const key = earnedKeys().find((k) => k.split(":")[0] === path);
    if (!key) throw new ApiError(404, "No badges on that path.");
    const p = parsePathKey(key);
    const items = p
      ? stackBadges(p.spec, stepsOf(p.spec), p.done).map((b) => ({ ...b, isNew: false }))
      : (earnedByPath[key] ?? []).map(demoBadge);
    const earned = items.filter((b) => b.earned).length;
    return { title: p?.spec.title ?? DEMO_TITLE, earned, total: items.length, items };
  }, 120);
}
