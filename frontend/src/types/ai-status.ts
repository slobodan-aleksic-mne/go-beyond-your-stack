/** The header chip's view of the AI: the provider's state (health) and the user's AI assistance
 * setting, put together by features/ai/api.ts. */
export type AiStatus = {
  status: "online" | "unavailable";
  label: string;
  /** The "AI assistance" setting: false once the user turned it off ("AI off"). */
  enabled: boolean;
};
