/** GET /api/health → the LLM provider's state, shown in the header chip. */
export type AiStatus = {
  status: "online" | "unavailable";
  label: string;
  /** The "AI assistance" switch: false once the user turned it off ("AI off"). */
  enabled: boolean;
};
