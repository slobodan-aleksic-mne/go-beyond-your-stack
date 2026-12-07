// Mock only. A skill-graph skill's profile category (the Skills panel groups by it), from the
// graph and skill_kinds.json: languages, then by parent (Django → Framework, PostgreSQL → Database).
import graph from "../../../backend/seed/skills.json";
import { GRAPH_NAME, mockId, PARENT_OF, TIER_SKILL } from "./skillGraph";

const BY_NAME: Record<string, string> = {
  SQL: "Database",
  NoSQL: "Database",
  "Node.js": "Runtime",
  ".NET": "Runtime",
  CSS: "Language",
  HTML: "Language",
  AWS: "Cloud",
  Azure: "Cloud",
  "Google Cloud": "Cloud",
  DevOps: "DevOps",
  QA: "Testing",
  "Automation Testing": "Testing",
  // Test tools the graph files under a language (Jest, Cypress) or nowhere (Selenium).
  Jest: "Testing",
  Cypress: "Testing",
  Selenium: "Testing",
  "Project Management": "Concept",
  API: "Concept",
  AI: "Library",
};
const LANGUAGES = new Set(Object.values(TIER_SKILL));
const nodes = graph as { id: number; name: string; parent_id: number | null }[];
const parentName = new Map(
  nodes.flatMap((n) => {
    const p = nodes.find((x) => x.id === n.parent_id);
    return p ? [[mockId(n.name), p.name] as const] : [];
  }),
);

export function graphCategory(id: string): string {
  const name = GRAPH_NAME[id] ?? id;
  if (LANGUAGES.has(id)) return "Language";
  if (BY_NAME[name]) return BY_NAME[name];
  const parent = parentName.get(id);
  if (parent && BY_NAME[parent] && BY_NAME[parent] !== "Language") return BY_NAME[parent];
  // A child of a language or a platform is a framework (Django, React.js, Express.js).
  return PARENT_OF[id] || parent ? "Framework" : "Tooling";
}

/** Every graph skill as a search option. */
export const graphOptions = () =>
  nodes.map((n) => ({
    skillId: mockId(n.name),
    name: n.name,
    category: graphCategory(mockId(n.name)),
  }));
