// Mock only. One small feature (a /health check) in each graph framework: a server answers it, a
// UI shows it. A framework step with no hand-written code compares it with a framework the user
// knows. Fixed text, like langSnippets.ts: the AI never writes or runs code here.
import type { CodeSample } from "@/types";

import { chainOf } from "../homeChains";
import { homeStackOf } from "../homeStack";
import { scenario } from "../scenario";
import { GRAPH_NAME } from "../skillGraph";
import { knownBefore } from "./owned";

type Kind = "server" | "ui";
const S = (code: string) => ({ kind: "server" as Kind, code });
const U = (code: string) => ({ kind: "ui" as Kind, code });

const SNIPPETS: Record<string, { kind: Kind; code: string }> = {
  nodejs: S(
    'import { createServer } from "node:http";\n\ncreateServer((req, res) => {\n  if (req.url === "/health") {\n    res.setHeader("Content-Type", "application/json");\n    return res.end(JSON.stringify({ status: "ok" }));\n  }\n  res.statusCode = 404;\n  res.end();\n}).listen(3000);',
  ),
  express: S(
    'const app = express();\n\napp.get("/health", (req, res) => {\n  res.json({ status: "ok" });\n});\n\napp.listen(3000);',
  ),
  nest: S(
    '@Controller("health")\nexport class HealthController {\n  @Get()\n  check() {\n    return { status: "ok" };\n  }\n}',
  ),
  django: S(
    'def health(request):\n    return JsonResponse({"status": "ok"})\n\nurlpatterns = [path("health", health)]',
  ),
  flask: S(
    'app = Flask(__name__)\n\n@app.get("/health")\ndef health():\n    return {"status": "ok"}',
  ),
  fastapi: S('app = FastAPI()\n\n@app.get("/health")\ndef health():\n    return {"status": "ok"}'),
  "spring-boot": S(
    '@RestController\nclass HealthController {\n    @GetMapping("/health")\n    Map<String, String> health() {\n        return Map.of("status", "ok");\n    }\n}',
  ),
  laravel: S(
    "Route::get('/health', function () {\n    return response()->json(['status' => 'ok']);\n});",
  ),
  next: S(
    '// app/api/health/route.ts\nexport function GET() {\n  return Response.json({ status: "ok" });\n}',
  ),
  react: U(
    'function Health() {\n  const [status, setStatus] = useState("…");\n  useEffect(() => {\n    fetch("/health").then((r) => r.json()).then((d) => setStatus(d.status));\n  }, []);\n  return <p>API: {status}</p>;\n}',
  ),
  angular: U(
    '@Component({ selector: "app-health", template: `<p>API: {{ status() }}</p>` })\nexport class HealthComponent {\n  status = toSignal(\n    inject(HttpClient).get<{ status: string }>("/health").pipe(map((d) => d.status)),\n  );\n}',
  ),
  vue: U(
    '<script setup>\nconst status = ref("…");\nonMounted(async () => {\n  status.value = (await (await fetch("/health")).json()).status;\n});\n</script>\n\n<template><p>API: {{ status }}</p></template>',
  ),
  flutter: U(
    "FutureBuilder(\n  future: http.get(Uri.parse('/health')),\n  builder: (context, snap) => Text(\n    'API: ${snap.hasData ? jsonDecode(snap.data!.body)['status'] : '…'}',\n  ),\n)",
  ),
};

// Hand-written plan steps that are a framework under another id.
const ALIAS: Record<string, string> = {
  "laravel-routing": "laravel",
  "spring-web": "spring-boot",
};
const snippetOf = (id: string) => SNIPPETS[id] ?? SNIPPETS[ALIAS[id] ?? ""];
const nameOf = (id: string) => GRAPH_NAME[ALIAS[id] ?? id] ?? GRAPH_NAME[id] ?? id;

/** The /health feature in a framework the user knows next to the step's framework, the same kind
 * (server or UI) first and the home stack's frameworks before the rest; null when there is none. */
export function frameworkPair(
  stepId: string,
): { fromName: string; code: { from: CodeSample; to: CodeSample } } | null {
  const to = snippetOf(stepId);
  if (!to) return null;
  const known = knownBefore();
  const homeIds = chainOf(homeStackOf(scenario().user?.homeStack))?.ids ?? [];
  const ids = [...homeIds.slice().reverse(), ...Object.keys(SNIPPETS)];
  const mine = ids.filter(
    (id, i) =>
      id !== stepId &&
      id !== ALIAS[stepId] &&
      SNIPPETS[id] &&
      known.has(id) &&
      ids.indexOf(id) === i,
  );
  const from = mine.find((id) => SNIPPETS[id]?.kind === to.kind) ?? mine[0];
  const a = from && SNIPPETS[from];
  if (!from || !a) return null;
  const side = a.kind === to.kind ? "the same in the new framework" : `the ${to.kind} side of it`;
  return {
    fromName: nameOf(from),
    code: {
      from: { label: `${nameOf(from)} · what you know`, code: a.code },
      to: { label: `${nameOf(stepId)} · ${side}`, code: to.code },
    },
  };
}
