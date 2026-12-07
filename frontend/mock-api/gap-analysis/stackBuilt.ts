// Mock only. Gap edits on the built Elixir / Phoenix path. Its versions are precomputed
// snapshots, so the gap offers the three changes they cover; each saves path version 3 and
// keeps finished steps, as a replan in the API does.
import { ApiError } from "@/api/client";
import type { GapCard, StackGap } from "@/types";

import { scenario, updateScenario } from "../core/scenario";
import { withHomeColumns } from "../core/homeColumns";

type Edit = { variant: string; name: string; maxDone: number };
const EDITS: Partial<Record<string, Edit>> = {
  "add:liveview": { variant: "v3-realtime", name: "Phoenix LiveView", maxDone: 2 },
  "remove:exunit": { variant: "v3-know-exunit", name: "ExUnit testing", maxDone: 2 },
  "remove:otp": { variant: "v3-know-otp", name: "OTP & GenServer", maxDone: 3 },
};
const DEMO_END =
  "The demo data covers one change to this path (version 2 → 3). Skip to the demo profile to start again, or pick a stack goal such as Node.js to edit freely.";
const OTHER =
  "On this demo path the gap can add Phoenix LiveView or remove ExUnit or OTP & GenServer. Pick a stack goal such as Node.js to edit freely.";

const open = (key: string) => {
  const e = EDITS[key];
  return e && scenario().variant === "v2" && scenario().done <= e.maxDone ? e : undefined;
};

/** POST or DELETE …/gap-items/{item_id} once the path exists: a replan to version 3. */
export function changeBuiltElixir(skillId: string, action: string): string {
  const s = scenario();
  if (s.variant !== "v2") throw new ApiError(422, DEMO_END);
  const edit = EDITS[`${action}:${skillId}`];
  if (!edit) throw new ApiError(422, OTHER);
  if (s.done > edit.maxDone)
    throw new ApiError(
      409,
      action === "remove"
        ? `You finished ${edit.name}: finished work stays on your path.`
        : `${edit.name} would come before steps you already finished; ask the AI coach instead.`,
    );
  updateScenario({
    variant: edit.variant,
    proposal: "applied",
    lastProposal: null,
    pathChangeUnseen: true,
    pathChangeBy: "gap",
  });
  const verb = action === "add" ? "added to" : "removed from";
  return `${edit.name} ${verb} your gap · saved as path version 3; finished steps stay done`;
}

/** Skills a version 3 path dropped, with the name the learn-first order uses. */
const DROPPED: Partial<Record<string, { id: string; short: string }>> = {
  "v3-know-exunit": { id: "exunit", short: "ExUnit" },
  "v3-know-otp": { id: "otp", short: "OTP" },
};

/** The snapshot gap without the skill this path version dropped. */
function withoutDropped(gap: StackGap): StackGap {
  const drop = DROPPED[scenario().variant];
  if (!drop) return gap;
  const keep = (id: string) => id !== drop.id;
  const { tree, order } = gap;
  return {
    ...gap,
    groups: gap.groups.map((g) => ({ ...g, cards: g.cards.filter((c) => keep(c.skillId)) })),
    tree: withHomeColumns({
      ...tree,
      nodes: tree.nodes
        .filter((n) => keep(n.id))
        .map((n) => ({ ...n, needs: n.needs.filter(keep), unlocks: n.unlocks.filter(keep) })),
      edges: tree.edges.filter((e) => keep(e.from) && keep(e.to)),
    }),
    order: order && {
      ...order,
      text: order.text
        .split(" → ")
        .filter((t) => t !== drop.short)
        .join(" → "),
    },
  };
}

/** The built gap with the edits that are open right now. */
export function builtElixirGap(snapshotGap: StackGap): StackGap {
  const gap = withoutDropped(snapshotGap);
  const v2 = scenario().variant === "v2";
  const removable = (c: GapCard) => open(`remove:${c.skillId}`) !== undefined;
  const liveview = open("add:liveview");
  return {
    ...gap,
    editable: v2,
    lockNote: v2
      ? "Your path (version 2) is built from this gap. Adding or removing a skill saves version 3; finished steps stay done."
      : "Path version 3 is built from this gap. The demo data covers one change to this path; pick a stack goal such as Node.js to edit freely.",
    groups: gap.groups.map((g) => ({
      ...g,
      cards: g.cards.map((c) => ({ ...c, removable: removable(c) })),
    })),
    addable: liveview ? [{ skillId: "liveview", name: liveview.name }] : [],
  };
}
