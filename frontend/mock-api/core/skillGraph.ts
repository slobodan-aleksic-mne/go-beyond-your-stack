// Mock only. The skill graph's parent links, combined with seed/skill_kinds.json: the same two
// files the Rust seeder reads. A parent that is a language or a platform is learned first
// (Python → Django, JavaScript → Node.js → Express); under a group (DevOps, QA) it is a category.
import graph from "../../../backend/seed/skills.json";
import kinds from "../../../backend/seed/skill_kinds.json";

type Node = { id: number; name: string; parent_id: number | null };

const SPECIAL: Record<string, string> = {
  "c#": "csharp",
  "c++": "cpp",
  ".net": "dotnet",
  ".net core": "dotnet-core",
  golang: "go",
  node: "nodejs",
};

/** The mock's skill id for a graph name: "React.js" → "react", "Spring Boot" → "spring-boot". */
export function mockId(name: string): string {
  const n = name.toLowerCase().replace(/\.js$/, "");
  return SPECIAL[n] ?? n.replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
}

const nodes = graph as Node[];
const byId = new Map(nodes.map((n) => [n.id, n]));
const languages = Object.values(kinds.languages).filter((l): l is string => l !== null);
const learnedFirst = new Set([...languages, ...kinds.platforms]);
const reversed = new Set(kinds.reversed.map((r) => `${r.parent}>${r.child}`));

/** Child → parent, by mock id, for every link where the parent is learned first. */
export const PARENT_OF: Partial<Record<string, string>> = {};
/** Display names by mock id, for a parent added to the profile. */
export const GRAPH_NAME: Partial<Record<string, string>> = {};
for (const n of nodes) {
  GRAPH_NAME[mockId(n.name)] = n.name;
  const p = n.parent_id === null ? undefined : byId.get(n.parent_id);
  if (!p) continue;
  if (reversed.has(`${p.name}>${n.name}`)) PARENT_OF[mockId(p.name)] = mockId(n.name);
  else if (learnedFirst.has(p.name)) PARENT_OF[mockId(n.name)] = mockId(p.name);
}

/** Skills too small to stand for a stack or to suggest (JSON, jQuery), by mock id. */
export const MINOR = new Set(kinds.minor.map(mockId));

/** Each home stack row's language as a mock id; rows outside the graph (Ruby, Elixir) by name. */
export const TIER_SKILL: Record<string, string> = Object.fromEntries(
  Object.entries(kinds.languages).map(([row, name]) => [row, mockId(name ?? row)]),
);
