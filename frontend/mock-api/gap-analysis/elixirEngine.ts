// Mock only. Ana's Elixir / Phoenix path starts as the scripted demo (fixed versions v2, v3-…),
// which only knows a few gap edits. The first gap edit on her built path moves it onto the stack
// engine every other goal uses: same steps, same finished work, the version history kept, and
// from then on any graph or custom skill can be added or removed (a new path version each time).
import type { StackVersion } from "../core/scenario";
import { scenario, updateScenario } from "../core/scenario";

/** Skills the Elixir plan has that each demo version leaves out. */
const LEFT_OUT: Record<string, string[]> = {
  v2: ["liveview", "pubsub"],
  "v3-realtime": [],
  "v3-know-exunit": ["liveview", "pubsub", "exunit"],
  "v3-know-otp": ["liveview", "pubsub", "otp"],
  "v3-less-4": ["liveview", "pubsub", "exunit"],
  "v3-less-6": ["liveview", "pubsub", "exunit"],
};

const KEPT = "Kept from your earlier path versions";

/** The demo's own history as engine versions, so the version number carries on (v2 → v3 …). */
function historyOf(variant: string): StackVersion[] {
  const v2: StackVersion = {
    change: "add",
    names: "ExUnit",
    hours: 5,
    kept: [],
    lines: [KEPT],
    where: "by approving the AI suggestion",
  };
  if (variant === "v2") return [v2];
  const v3: StackVersion =
    variant === "v3-realtime"
      ? {
          change: "add",
          names: "Phoenix LiveView, Phoenix PubSub",
          hours: 12,
          kept: [],
          lines: [KEPT],
          where: "from the AI coach",
        }
      : {
          change: "remove",
          names: variant === "v3-know-otp" ? "OTP & GenServer" : "ExUnit testing",
          hours: -5,
          kept: [],
          lines: [KEPT],
          where: "from the AI coach",
        };
  return [v2, v3];
}

/** Ana's demo path is on the engine (after her first gap edit on the built path). */
export const elixirOnEngine = (): boolean => scenario().variant === "stack-elixir";

/** Moves a built Elixir demo path onto the stack engine; a no-op otherwise. */
export function moveElixirToEngine(): void {
  const s = scenario();
  if (s.goal !== "elixir" || !s.pathGenerated || elixirOnEngine()) return;
  const removed = LEFT_OUT[s.variant] ?? LEFT_OUT.v2 ?? [];
  updateScenario({
    variant: "stack-elixir",
    stackGaps: {
      ...s.stackGaps,
      elixir: { removed, added: [], versions: historyOf(s.variant) },
    },
  });
}
