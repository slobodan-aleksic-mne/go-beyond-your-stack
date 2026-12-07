// Mock read of the profile header: what the profile drives, badges and the four facts.
import { mockRead } from "../core/mode";
import { earnedKeys } from "../core/paths";
import { scenario } from "../core/scenario";
import { effectiveSkills } from "../core/skillYears";
import { stackEarned, stackLearned } from "../core/stacks/profile";
import type { Profile, StackOption } from "@/types";

import data from "./mocks/profile.json";
import { stackOptionsFor } from "../core/goalStacks";
import { stackIcon } from "../core/stackIcons";
import { stackBadges } from "../core/stacks/badges";
import { parsePathKey } from "../core/stacks/edits";
import { activeStack } from "../core/stacks/session";
import { stepsOf } from "../core/stacks/spec";
import { knownBefore } from "../core/stacks/owned";
import { journeyState } from "../progress/journey";

const stacksByHome = data.goalStacksByHome as Partial<Record<string, StackOption[]>>;
const learnedByPath = data.learned as Partial<Record<string, { skillId: string; level: number }[]>>;
const earnedByPath = data.earned as Partial<Record<string, string[]>>;
const homeOf = () => scenario().user?.homeStack ?? "";

function tagline(): string {
  const s = scenario();
  const done = journeyState().finished;
  if (done) return `${done.title}. Choose your next goal to keep going beyond your stack.`;
  const from = homeOf().split(" / ").pop() ?? "";
  const target = stackOptionsFor(homeOf(), stacksByHome, knownBefore()).find(
    (t) => t.id === s.goal,
  );
  const aim =
    s.goal === "project"
      ? "Working toward your project."
      : s.goal === "role"
        ? `Aiming for ${data.roles[0]?.label ?? "a new role"}.`
        : `Moving from ${from} to ${target?.label.split(" / ").pop() ?? "a new stack"}.`;
  return `${aim} Your profile drives the gap, the path and the coach.`;
}

/** GET /api/users/{id}/profile: header line, badges and the four facts, all from the API. */
export function fetchProfile(userId: string): Promise<Profile> {
  return mockRead(() => {
    const s = scenario();
    const paths = earnedKeys();
    const finished = paths.flatMap((k) => learnedByPath[k] ?? stackLearned(k));
    // Finished skills count once the user has a level for them (completion is not mastery).
    const learned = finished.filter((f) => (s.learnedLevels[f.skillId] ?? f.level) > 0).length;
    // One logo badge per path with earned badges; hovering names them, clicking lists them.
    const badges = paths.flatMap((k) => {
      const titles = earnedByPath[k] ?? stackEarned(k);
      if (!titles.length) return [];
      const title = parsePathKey(k)?.spec.title ?? "Elixir / Phoenix";
      const n = titles.length;
      return [
        {
          path: k.split(":")[0] ?? k,
          title,
          icon: stackIcon(title),
          earned: n,
          hint: `${title} · ${n} ${n === 1 ? "badge" : "badges"}: ${titles.join(", ")}`,
        },
      ];
    });
    const mine = effectiveSkills(s.skills);
    const years = Math.max(0, ...mine.map((x) => x.years ?? 0));
    const strongest = [...mine].sort(
      (a, b) => b.level - a.level || (b.years ?? 0) - (a.years ?? 0),
    )[0];
    // Badges still to earn on the active path; none once the goal is finished.
    const a = activeStack();
    const open = a ? stackBadges(a.spec, stepsOf(a.spec), a.done).filter((b) => !b.earned) : null;
    const toEarn = journeyState().active
      ? (open?.length ?? data.badgeTotal - badges.reduce((n, b) => n + b.earned, 0))
      : 0;
    return {
      userId,
      displayName: s.user?.name ?? "",
      homeStack: homeOf(),
      tagline: tagline(),
      badges,
      badgesToEarn: s.pathGenerated && toEarn > 0 ? `${toEarn} more to earn on Progress` : null,
      facts: [
        {
          label: "Experience",
          value: `${years} ${years === 1 ? "year" : "years"}`,
          note: homeOf() ? `in ${homeOf()}` : "across your roles",
        },
        { label: "Home skills", value: String(s.skills.length), note: "from your own experience" },
        { label: "Learned on the path", value: String(learned), note: "levels you set" },
        {
          label: "Strongest",
          value: strongest
            ? `${strongest.name} · ${data.levelWords[strongest.level - 1] ?? ""}`
            : "None yet",
          note: strongest ? `level ${strongest.level} of 5` : "add a skill",
        },
      ],
    };
  });
}
