// Mock only. One small task (keep the even numbers, double them) in each STACK_TIERS.md language,
// so a step with no hand-written code still shows "your language ↔ the new one" side by side.
// Fixed text shown under the step's note: the AI never writes or runs code here.
import type { CodeSample } from "@/types";

import { goalRowOf, rowLabel } from "../homeChains";
import { rowOf } from "../homeStack";

const SNIPPETS: Record<string, string> = {
  "TypeScript (Node.js)":
    "function evensDoubled(xs: number[]): number[] {\n  return xs\n    .filter((x) => x % 2 === 0)\n    .map((x) => x * 2);\n}",
  "JavaScript (Node.js)":
    "function evensDoubled(xs) {\n  return xs\n    .filter((x) => x % 2 === 0)\n    .map((x) => x * 2);\n}",
  Python: "def evens_doubled(xs: list[int]):\n    return [x * 2 for x in xs if x % 2 == 0]",
  PHP: "function evensDoubled(array $xs): array {\n    return array_map(fn($x) => $x * 2,\n        array_filter($xs, fn($x) => $x % 2 === 0));\n}",
  Ruby: "def evens_doubled(xs)\n  xs.select(&:even?).map { |x| x * 2 }\nend",
  Java: "List<Integer> evensDoubled(List<Integer> xs) {\n    return xs.stream().filter(x -> x % 2 == 0)\n        .map(x -> x * 2).toList();\n}",
  "C# (.NET)":
    "List<int> EvensDoubled(List<int> xs) =>\n    xs.Where(x => x % 2 == 0)\n      .Select(x => x * 2)\n      .ToList();",
  Kotlin:
    "fun evensDoubled(xs: List<Int>): List<Int> =\n    xs.filter { it % 2 == 0 }.map { it * 2 }",
  Scala: "def evensDoubled(xs: List[Int]): List[Int] =\n  xs.filter(_ % 2 == 0).map(_ * 2)",
  Swift:
    "func evensDoubled(_ xs: [Int]) -> [Int] {\n    xs.filter { $0 % 2 == 0 }.map { $0 * 2 }\n}",
  Dart: "List<int> evensDoubled(List<int> xs) =>\n    xs.where((x) => x.isEven)\n      .map((x) => x * 2)\n      .toList();",
  Go: "func evensDoubled(xs []int) []int {\n\tout := []int{}\n\tfor _, x := range xs {\n\t\tif x%2 == 0 {\n\t\t\tout = append(out, x*2)\n\t\t}\n\t}\n\treturn out\n}",
  Rust: "fn evens_doubled(xs: &[i32]) -> Vec<i32> {\n    xs.iter()\n        .filter(|x| *x % 2 == 0)\n        .map(|x| x * 2)\n        .collect()\n}",
  "C / C++":
    "std::vector<int> evensDoubled(const std::vector<int>& xs) {\n  std::vector<int> out;\n  for (int x : xs) if (x % 2 == 0) out.push_back(x * 2);\n  return out;\n}",
  Elixir:
    "def evens_doubled(xs) do\n  xs\n  |> Enum.filter(&(rem(&1, 2) == 0))\n  |> Enum.map(&(&1 * 2))\nend",
  Clojure: "(defn evens-doubled [xs]\n  (->> xs (filter even?) (map #(* 2 %))))",
};

/** The same task in the home language and the goal's; null when either is unknown or the same. */
export function languagePair(
  home: string,
  goal: string,
): { from: CodeSample; to: CodeSample } | null {
  const from = rowOf(home);
  const to = goalRowOf(goal);
  const a = from ? SNIPPETS[from] : undefined;
  const b = to ? SNIPPETS[to] : undefined;
  if (!a || !b || from === to) return null;
  return {
    from: { label: `${rowLabel(from)} · what you know`, code: a },
    to: { label: `${rowLabel(to ?? "")} · the same in the new language`, code: b },
  };
}
