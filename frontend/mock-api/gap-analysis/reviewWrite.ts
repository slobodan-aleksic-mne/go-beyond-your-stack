// Mock writes for role and project goals: store the user's choice as a letter or a custom entry.
import { ApiError } from "@/api/client";
import { scenario, updateScenario } from "../core/scenario";

import { current, toLetter, type Kind } from "./review";

/** POST …/gap/suggestions/{sid}/approve|reject, POST|DELETE …/gap/items/{skill}, and undo. */
export function changeReview(kind: Kind, skillId: string, action: string): void {
  const { data, key, letters, custom } = current(kind);
  const c = custom.find((x) => x.skillId === skillId);
  if (c) {
    const next = action === "remove" && c.letter === "S" ? null : toLetter[action]?.[c.letter];
    const list =
      next === null
        ? custom.filter((x) => x !== c)
        : custom.map((x) => (x === c ? { ...x, letter: next ?? x.letter } : x));
    updateScenario({ reviewCustom: { ...scenario().reviewCustom, [kind]: list } });
    return;
  }
  const index = data.items.findIndex((it) => it.skillId === skillId);
  if (index < 0) throw new ApiError(404, "That skill is not in this list.");
  const next = letters
    .split("")
    .map((l, i) => (i === index ? (toLetter[action]?.[l] ?? l) : l))
    .join("");
  updateScenario({ review: { ...scenario().review, [key]: next } });
}

/** POST …/gap/items with a custom skill: saved as a suggestion until the user approves it. */
export function addReviewCustom(kind: Kind, name: string, draftId?: string): void {
  const trimmed = name.trim().slice(0, 80);
  if (!trimmed)
    throw new ApiError(422, "Name the skill.", { name: "Name the skill (up to 80 characters)." });
  const { custom } = current(kind);
  const skillId = `custom-${trimmed.toLowerCase().replace(/\W+/g, "-")}`;
  if (custom.some((x) => x.skillId === skillId)) return;
  const list = [...custom, { skillId, name: trimmed, letter: "S", draftId }];
  updateScenario({ reviewCustom: { ...scenario().reviewCustom, [kind]: list } });
}

/** POST …/gap/suggestions/approve-all: one transaction. */
export function approveAll(kind: Kind): void {
  const { key, letters, custom } = current(kind);
  updateScenario({
    review: { ...scenario().review, [key]: letters.replaceAll("S", "A") },
    reviewCustom: {
      ...scenario().reviewCustom,
      [kind]: custom.map((x) => (x.letter === "S" ? { ...x, letter: "A" } : x)),
    },
  });
}
