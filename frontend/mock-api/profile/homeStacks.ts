// Mock only. The home stacks a profile can choose (GET /api/v1/home-stacks, paged): a language of the
// stack tiers table, optionally with a framework under it ("Python / Django").
import { homeStackLabels } from "../core/homeStack";

export const homeStackNames = (): string[] => homeStackLabels();
