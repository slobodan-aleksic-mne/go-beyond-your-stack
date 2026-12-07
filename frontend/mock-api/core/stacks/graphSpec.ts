// Mock only. A goal with no hand-written plan ("Python / Django", "Ruby / Rails") gets one from
// the skill graph: the chain's language and frameworks in order, a test tool and a capstone.
// No carry-over notes or resources: those are never invented, so the head start starts at 0.
import { graphCategory } from "../graphCategory";
import { graphChainOf, type HomeChain } from "../homeChains";
import { GRAPH_NAME, MINOR, PARENT_OF, TIER_SKILL } from "../skillGraph";
import type { StackSkill, StackSpec } from "./spec";

import { orderWhy } from "./why";
const name = (id: string) => GRAPH_NAME[id] ?? id;

/** Graph skills directly under this one (not languages, not minor ones), A–Z. */
function childrenOf(id: string): string[] {
  const languages = new Set(Object.values(TIER_SKILL));
  return Object.entries(PARENT_OF)
    .flatMap(([child, p]) =>
      p === id && !languages.has(child) && !MINOR.has(child) ? [child] : [],
    )
    .sort((a, b) => name(a).localeCompare(name(b)));
}

function skill(id: string, n: string, tier: 1 | 2, hours: number, needs: string[]): StackSkill {
  return {
    id,
    name: n,
    short: n,
    category: graphCategory(id),
    tier,
    hours,
    target: 3,
    base: 0,
    needs,
    home: null,
    carry: null,
    newConcept: null,
    why: "",
    transfer: `Learn ${n} from its official docs, then use it in your project.`,
    template: `${n}: work through the official docs, then use it in one small feature.`,
    code: null,
    exercise: {
      prompt: `Use ${n} in a small piece of your project.`,
      items: [`${n} is set up`, "One feature uses it", "A test covers it"],
    },
    resources: [],
    source: "graph",
  };
}

/** Language and tooling first, then each framework of the chain in order, then testing. */
function build(chain: HomeChain): StackSpec {
  const [root = "", ...frameworks] = chain.ids;
  const labels = chain.label.split(" / ");
  const lang = labels[0] ?? name(root);
  const last = chain.ids[chain.ids.length - 1] ?? root;
  const tooling = `${root}-tooling`;
  const skills = [
    skill(root, lang, 1, 10, []),
    skill(tooling, `${lang} packages & tooling`, 1, 4, [root]),
    ...frameworks.map((id, i) =>
      skill(id, labels[i + 1] ?? name(id), 2, 8, [
        chain.ids[i] === root ? tooling : (chain.ids[i] ?? root),
      ]),
    ),
  ];
  // The graph's test tool under the framework or language (Jest), else testing in the language.
  const tool = [...childrenOf(last), ...childrenOf(root)].find(
    (id) => graphCategory(id) === "Testing" && !chain.ids.includes(id),
  );
  // A chain that ends in a test tool ("JavaScript / Jest") already is the testing step.
  if (graphCategory(last) !== "Testing")
    skills.push(
      skill(tool ?? `${root}-testing`, tool ? name(tool) : `Testing in ${lang}`, 2, 4, [
        frameworks.length ? last : tooling,
      ]),
    );
  // Why each step sits where it does: the step it builds on, by name.
  for (const s of skills) s.why = orderWhy(s, skills);
  const first = skills[0];
  if (first) first.newConcept = `New for you: ${lang} itself; everything else builds on it.`;
  const target = frameworks.length ? (labels[labels.length - 1] ?? name(last)) : lang;
  return {
    title: chain.label,
    target,
    tier: "medium",
    headStart: 0,
    badgeNew: { id: "first", title: "First steps", description: `Finish ${lang}` },
    capstone: {
      id: `${root}-capstone`,
      name: frameworks.length ? `Build a ${target} app` : `Build a ${lang} command-line tool`,
      why: "Put it together in one small project with tests.",
      exercise: frameworks.length
        ? `Ship a small ${target} app with one feature end to end and tests.`
        : `Write a ${lang} command-line tool that reads a file and reports on it, with tests.`,
      items: ["It runs end to end", "Bad input gets a clear error", "The tests pass"],
      resources: [],
    },
    skills,
    fromGraph: true,
    // A few graph skills right under the stack, enough to try "Add skill to gap"; no resources.
    extras: [...childrenOf(last), ...childrenOf(root)]
      .filter((id, i, all) => all.indexOf(id) === i && !skills.some((s) => s.id === id))
      .slice(0, 4)
      .map((id) => ({ id, name: name(id), hours: 4 })),
  };
}

const cache = new Map<string, StackSpec>();
/** The generated plan for a "g-…" goal key, or undefined for any other key. */
export function graphSpecOf(key: string): StackSpec | undefined {
  if (!key.startsWith("g-")) return undefined;
  const hit = cache.get(key);
  if (hit) return hit;
  const chain = graphChainOf(key);
  if (!chain) return undefined;
  const spec = build(chain);
  cache.set(key, spec);
  return spec;
}
