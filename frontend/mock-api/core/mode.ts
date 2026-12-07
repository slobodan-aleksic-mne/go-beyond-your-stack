// Mock only, deleted with mock-api/. Switches that stand in for backend conditions, set from the
// page URL (src/api/demoSwitches.ts posts them once per page load):
//   ?llm=failing | ?llm=ok   the LLM provider fails (LLM_PROVIDER=failing) or works
//   ?conflict=once           the next path change gets 409, as if another tab saved first
//   ?fail=once               reads get a 500 for 2 s (outlasts one retry)
//   ?missed=2                the study plan started 2 study days ago with nothing done since
import { ApiError } from "@/api/client";

const flags = new Map<string, string>();
let failUntil = 0;

/** POST /api/demo/switches (dev only, not in the contract): the page's URL switches. */
export function setSwitches(params: Record<string, string | undefined>): void {
  if (params.llm === "ok" || params.llm === "failing") flags.set("llm", params.llm);
  if (params.conflict === "once") flags.set("conflict", "once");
  if (params.fail === "once") failUntil = Date.now() + 2000;
  if (/^[1-9]$/.test(params.missed ?? "")) flags.set("missed", params.missed ?? "");
}

const flag = (name: string): string | null => flags.get(name) ?? null;

/** The provider alone (health): ?llm=failing, whatever the user's AI assistance setting says. */
export const providerMode = (): "ok" | "failing" => (flag("llm") === "failing" ? "failing" : "ok");

export function llmMode(): "ok" | "failing" {
  return flag("llm") === "failing" || aiOff() ? "failing" : "ok";
}

/** The ai-assistance setting (PATCH …/settings/ai-assistance). Off, every LLM call fails as in an
 * outage, so each AI spot shows its labelled fallback (the Rust API: the service reads the
 * setting and goes straight to the fallback). */
export const setAiOff = (off: boolean) => (off ? flags.set("aiOff", "1") : flags.delete("aiOff"));
export const aiOff = () => flags.has("aiOff");

/** The study days ?missed=N pretends were skipped, once; 0 otherwise. */
export function takeMissed(): number {
  const n = Number(flag("missed") ?? 0);
  flags.delete("missed");
  return n;
}

/** True once after ?conflict=once. */
export function takeConflict(): boolean {
  if (flag("conflict") !== "once") return false;
  flags.delete("conflict");
  return true;
}

/** Latency, so loading states show as they will with the API; then the 500 from ?fail=once. */
export async function mockRead<T>(produce: () => T, ms = 250): Promise<T> {
  await new Promise((resolve) => setTimeout(resolve, ms));
  if (Date.now() < failUntil) {
    throw new ApiError(500, "Something went wrong on our side.");
  }
  return structuredClone(produce());
}

export async function mockWrite<T>(produce: () => T, ms = 300): Promise<T> {
  await new Promise((resolve) => setTimeout(resolve, ms));
  return structuredClone(produce());
}

/** A precomputed snapshot; a missing one is a 422, as the API would answer an unsupported case. */
export function snapshot<T>(table: Partial<Record<string, T>>, key: string): T {
  const found = table[key];
  if (found === undefined) throw new ApiError(422, "This case is not available in the demo data.");
  return found;
}
