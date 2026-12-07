// Mock only, deleted when the Rust API is wired in. A json-server that stands in for the API:
// the demo state lives in mock-api/db.json (so it survives reloads and restarts), and every
// /api route runs the mock endpoint that computes what the API will. Vite proxies /api here.
// Run: npm run dev (starts it) or npm run mock. Reset: delete mock-api/db.json.
import { existsSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

import jsonServer from "json-server";

import { ApiError } from "@/api/client";

import { bindStore } from "./core/store";
import { readForm } from "./multipart";
import { routes } from "./routes";

/** ErrorBody.code for a status (backend/DTOS.md). */
const codeOf = (status: number) =>
  ({
    400: "bad_request",
    404: "not_found",
    409: "conflict",
    422: "invalid",
    503: "ai_unavailable",
  })[status] ?? "internal";

const PORT = Number(process.env.MOCK_API_PORT ?? 3001);
const DB = fileURLToPath(new URL("./db.json", import.meta.url));
if (!existsSync(DB)) writeFileSync(DB, JSON.stringify({ scenario: {} }, null, 2));

const server = jsonServer.create();
const router = jsonServer.router(DB);
bindStore({
  // { current, users } under "scenario"; an empty object is a first visit.
  read: () => router.db.get("scenario").value() as unknown,
  write: (value) => router.db.set("scenario", value).write(),
});

server.use(jsonServer.defaults({ logger: true, noCors: true }));
server.use(jsonServer.bodyParser);

for (const r of routes) {
  server[r.method](`/api${r.path}`, async (req, res) => {
    try {
      const form = r.multipart ? await readForm(req) : undefined;
      const query = req.query as Record<string, string | undefined>;
      const out = await r.handler({ params: req.params, query, body: req.body, form });
      if (out === undefined) res.status(204).end();
      else res.status(r.status ?? 200).json(out);
    } catch (e) {
      if (e instanceof ApiError) {
        res
          .status(e.status)
          .json({ error: e.message, code: e.code || codeOf(e.status), fields: e.fields });
        return;
      }
      console.error(e);
      res.status(500).json({ error: "Something went wrong on our side.", code: "internal" });
    }
  });
}

server.use("/api", (req, res) => {
  res
    .status(404)
    .json({ error: `No mock endpoint for ${req.method} /api${req.path}`, code: "not_found" });
});
// The raw demo state, for debugging: GET http://localhost:3001/db/scenario
server.use("/db", router);

server.listen(PORT, () => console.log(`Mock API (json-server) on http://localhost:${PORT}`));
