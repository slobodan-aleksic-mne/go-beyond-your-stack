/** GET /api/health: which LLM provider the API runs with, for the provider strip. */
export type Health = {
  status: "ok";
  provider: string;
  model: string | null;
};
