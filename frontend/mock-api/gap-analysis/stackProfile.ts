// Mock only, deleted with mock-api/. The Elixir / Phoenix snapshots were written for Ana (Python,
// Django, PostgreSQL, Docker). This applies the signed-in user's profile to them, as the API
// would compute it: only skills the user has appear under "Your stack" and carry over, a skill
// partly known through a missing one starts from level 0, and the head start shrinks with them.
import type { GapCard, StackGap } from "@/types";

import { scenario } from "../core/scenario";
import { HOME_NAMES } from "../core/stacks/spec";
import { withHomeColumns } from "../core/homeColumns";

const homeTitle = () => scenario().user?.homeStack || "Starting fresh";

/** Snapshot text that names a home skill the user lacks (e.g. "your Python carries over"). */
function scrub(text: string, missing: string[], instead: string): string {
  return missing.some((n) => text.includes(n)) ? instead : text;
}

export function withProfile(gap: StackGap): StackGap {
  const levels = new Map(scenario().skills.map((s) => [s.skillId, s.level]));
  const homes = gap.tree.nodes.filter((n) => n.state === "have");
  const lost = new Set(homes.filter((n) => !levels.has(n.id)).map((n) => n.id));
  const carried = gap.tree.edges.filter((e) => e.kind === "carries_over");
  // With none of the home skills, nothing carries over (e.g. "pip / poetry → Mix" needs Python).
  const none = homes.length > 0 && lost.size === homes.length;
  const orphaned = new Set(carried.filter((e) => lost.has(e.from)).map((e) => e.to));
  const missing = Object.entries(HOME_NAMES).flatMap(([id, n]) =>
    n && !levels.has(id) ? [n] : [],
  );
  const nameOf = new Map(gap.tree.nodes.map((n) => [n.id, n.name]));
  const needsOf = (id: string) =>
    gap.tree.edges
      .filter((e) => e.to === id && e.kind !== "carries_over")
      .map((e) => nameOf.get(e.from) ?? e.from);
  const nodes = gap.tree.nodes.flatMap((n) => {
    if (lost.has(n.id)) return [];
    if (n.state === "have") return [{ ...n, caption: `Level ${levels.get(n.id)} · carries over` }];
    if (n.state === "partly" && orphaned.has(n.id))
      return [
        { ...n, state: "locked" as const, caption: n.caption.replace("Partly known", "Locked") },
      ];
    return [n];
  });
  const card = (c: GapCard): GapCard => {
    if (!orphaned.has(c.skillId) && !(none && c.carry)) return c;
    const partly = c.stateTone === "partly";
    const needs = needsOf(c.skillId);
    return {
      ...c,
      carry: null,
      ...(partly && {
        stateTone: "locked" as const,
        stateLabel: needs.length ? `Locked · needs ${needs.join(", ")}` : "Ready to start",
        level: { ...c.level, from: 0, text: c.level.text.replace(/Lv \d/, "Lv 0") },
      }),
      priority: c.priority && {
        ...c.priority,
        reason: scrub(c.priority.reason, missing, "Prerequisites first."),
      },
    };
  };
  const held = homes.length - lost.size;
  const [, target] = gap.quest.title.split(" → ");
  return {
    ...gap,
    quest: {
      ...gap.quest,
      title: `${homeTitle()} → ${target ?? gap.quest.title}`,
      headStart: homes.length ? Math.round((gap.quest.headStart * held) / homes.length) : 0,
    },
    tree: withHomeColumns({
      ...gap.tree,
      nodes,
      edges: gap.tree.edges.filter((e) => !lost.has(e.from)),
    }),
    groups: gap.groups.map((g) => ({ ...g, cards: g.cards.map(card) })),
    startHere: gap.startHere && {
      ...gap.startHere,
      text: scrub(gap.startHere.text, missing, "Everything else builds on it."),
    },
  };
}
