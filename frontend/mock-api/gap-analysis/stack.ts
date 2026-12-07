// Mock endpoints for the Elixir stack goal: precomputed snapshots picked by the user's choices.
import { ApiError } from "@/api/client";
import { llmMode } from "../core/mode";
import { pathKey, scenario, updateScenario, type Scenario } from "../core/scenario";
import type { GapCard, GapOrder, GapPriority, StackGap } from "@/types";
import { draftOf } from "./customDraft";
import { withProfile } from "./stackProfile";
import { builtElixirGap, changeBuiltElixir } from "./stackBuilt";
import cards from "./mocks/stack-cards.json";
import stackLayouts from "./mocks/stack-layouts.json";

type Ranked = {
  order: GapOrder | null;
  ranks: Record<string, GapPriority>;
  startHere: StackGap["startHere"];
};
type Layout = Omit<StackGap, "groups" | "order" | "startHere"> & {
  groups: { id: string; title: string; meta: string; cards: Partial<GapCard>[] }[];
  priority: Record<"ok" | "failing", Ranked>;
};
const byKey = stackLayouts.layouts as unknown as Record<string, Layout>;
const phaseByPath = stackLayouts.phaseByPath as Partial<Record<string, string>>;
const statics = cards as Record<string, Partial<GapCard>>;
const NOTICE =
  "AI unavailable. Suggestions come from the fallback catalog; the skills from the graph are unchanged.";
const CUSTOM_NOTE = "A custom skill: saved to your graph; the AI suggests where it fits.";
const CUSTOM_BUILT =
  "On this demo path, custom skills can join the gap before the path is built. Pick a stack goal such as Node.js to add one now.";
const ONE_REMOVAL = "In this demo you can remove one skill at a time. Add the last one back first.";

/** Before the path: the user's gap choices. After it: the gap for this path state. */
function layoutKey(): string {
  const s = scenario();
  if (!s.pathGenerated) return `pre|${s.exunit}|${s.liveview ? 1 : 0}|${s.removed ?? "none"}`;
  return `${phaseByPath[pathKey()] ?? ""}|approved|${s.liveview || s.variant === "v3-realtime" ? 1 : 0}|none`;
}

function customCard(c: Scenario["custom"][number], failing: boolean): GapCard {
  const draft = draftOf(c.draftId);
  const label = {
    suggested: failing
      ? "Waiting for approval · placed by the skill graph"
      : "Waiting for approval · the AI suggests Tier 2",
    in_gap: "In your gap · custom skill",
    rejected: "Rejected · not in your gap",
  }[c.status];
  return {
    skillId: c.skillId,
    name: c.name,
    xp: 0,
    source: failing ? "fallback" : "ai",
    status: c.status,
    stateLabel: label,
    stateTone: c.status === "rejected" ? "muted" : "locked",
    unlocks: null,
    carry: null,
    newConcept: draft?.description ?? CUSTOM_NOTE,
    level: { from: 0, to: 3, text: "Lv 0 → 3" },
    removable: !scenario().pathGenerated,
    reviewable: c.status !== "in_gap" && !scenario().pathGenerated,
    priority: null,
  };
}

/** GET /api/v1/users/{user_id}/gap-items for the Elixir / Phoenix stack goal. */
export function stackGap(): StackGap {
  const layout = byKey[layoutKey()];
  if (!layout) throw new ApiError(422, ONE_REMOVAL);
  const failing = llmMode() === "failing";
  const { priority: byMode, ...rest } = layout;
  const ranked = byMode[failing ? "failing" : "ok"];
  const groups = layout.groups.map((g) => ({
    ...g,
    cards: g.cards.map((c) => {
      const card = {
        ...(c.skillId ? statics[c.skillId] : undefined),
        ...c,
        priority: ranked.ranks[c.skillId ?? ""] ?? null,
      } as GapCard;
      return failing && card.source === "ai" ? { ...card, source: "fallback" as const } : card;
    }),
  }));
  const custom = scenario().custom.map((c) => customCard(c, failing));
  const withCustom = groups.map((g) =>
    g.id === "tier2" ? { ...g, cards: [...g.cards, ...custom] } : g,
  );
  const gap: StackGap = {
    ...rest,
    order: ranked.order,
    startHere: ranked.startHere,
    groups: withCustom,
    notice: failing ? { text: NOTICE, pickStack: false } : null,
  };
  return withProfile(scenario().pathGenerated ? builtElixirGap(gap) : gap);
}

/** POST/DELETE …/gap-items and PATCH …/gap-items/{item_id} { status }: the user's choice, stored. */
export function changeStack(
  skillId: string,
  action: "approve" | "reject" | "undo" | "remove" | "add",
): string | undefined {
  const s = scenario();
  if (s.pathGenerated) return changeBuiltElixir(skillId, action);
  const custom = s.custom.find((c) => c.skillId === skillId);
  if (custom) {
    const status = {
      approve: "in_gap",
      reject: "rejected",
      undo: "suggested",
      add: "suggested",
      remove: null,
    }[action];
    updateScenario({
      custom: status
        ? s.custom.map((c) => (c.skillId === skillId ? ({ ...c, status } as typeof c) : c))
        : s.custom.filter((c) => c.skillId !== skillId),
    });
    return;
  }
  if (skillId === "exunit") {
    const next = {
      approve: "approved",
      reject: "rejected",
      undo: "suggested",
      remove: "removed",
      add: "approved",
    } as const;
    updateScenario({ exunit: next[action] });
  } else if (skillId === "liveview") {
    updateScenario({ liveview: action === "add" });
  } else if (action === "add") {
    if (s.removed === skillId) updateScenario({ removed: null });
  } else if (action === "remove") {
    if (s.removed && s.removed !== skillId) throw new ApiError(422, ONE_REMOVAL);
    updateScenario({ removed: skillId });
  }
}

/** POST …/gap-items with a custom skill: saved as a suggestion until the user approves it. */
export function addCustom(name: string, draftId?: string): void {
  const trimmed = name.trim().slice(0, 80);
  if (scenario().pathGenerated) throw new ApiError(422, CUSTOM_BUILT);
  if (!trimmed)
    throw new ApiError(422, "Name the skill.", { name: "Name the skill (up to 80 characters)." });
  const s = scenario();
  const skillId = `custom-${trimmed.toLowerCase().replace(/\W+/g, "-")}`;
  if (s.custom.some((c) => c.skillId === skillId)) return;
  updateScenario({
    custom: [...s.custom, { skillId, name: trimmed, status: "suggested", draftId }],
  });
}
