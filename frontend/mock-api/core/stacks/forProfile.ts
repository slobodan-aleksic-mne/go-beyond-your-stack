// Mock only. A stack spec fitted to the signed-in user's profile: carry-over only from skills
// they have, and the head start shrinks with it (none at all when nothing carries over).
import type { StackSpec } from "./spec";
import { orderWhy } from "./why";

/** Carry-overs only from skills the user has: without Python, nothing carries over from it. */
export function forUser(spec: StackSpec, have: Set<string>): StackSpec {
  const carries = spec.skills.filter((s) => s.carry).length;
  const skills = spec.skills.map((s) =>
    !s.home || have.has(s.home)
      ? s
      : {
          ...s,
          home: null,
          carry: null,
          base: 0,
          code: null,
          transfer: s.template,
          why: orderWhy(s, spec.skills),
        },
  );
  const kept = skills.filter((s) => s.carry).length;
  const headStart = carries ? Math.round((spec.headStart * kept) / carries) : 0;
  return { ...spec, skills, headStart };
}

/** Carry-over only from skills the profile has: without them a skill starts at level 0, and the
 * head start shrinks to the share of the stack's home skills the user still has. */
export function withProfile(spec: StackSpec, have: Set<string>): StackSpec {
  const homes = new Set(spec.skills.flatMap((s) => (s.home ? [s.home] : [])));
  const held = [...homes].filter((h) => have.has(h)).length;
  // A pair with no home skill behind it (e.g. "pip / poetry → go mod") needs some home skill.
  const skills = spec.skills.map((s) =>
    (s.home ? have.has(s.home) : held > 0 || !s.carry)
      ? s
      : { ...s, home: null, carry: null, base: 0, why: orderWhy(s, spec.skills) },
  );
  // Nothing left to carry over (a TypeScript user going to PHP): no head start.
  const share = homes.size ? held / homes.size : 1;
  const headStart = skills.some((s) => s.carry) ? Math.round(spec.headStart * share) : 0;
  return { ...spec, headStart, skills };
}

/** A plan built from the graph: skills the user has leave it (what needed them moves up), and
 * the head start is the share of the plan's hours they cover. */
export function withoutOwned(spec: StackSpec, have: Set<string>): StackSpec {
  const owned = spec.skills.filter((s) => have.has(s.id) || have.has(s.short.toLowerCase()));
  const total = spec.skills.reduce((h, s) => h + s.hours, 0);
  const held = owned.reduce((h, s) => h + s.hours, 0);
  const gone = new Set(owned.map((s) => s.id));
  const skills = spec.skills
    .filter((s) => !gone.has(s.id))
    .map((s) => ({
      ...s,
      needs: s.needs.filter((n) => !gone.has(n)),
      knownNeeds: [...(s.knownNeeds ?? []), ...s.needs.filter((n) => gone.has(n))],
    }));
  const known = [
    ...(spec.known ?? []),
    ...owned.map((s) => ({ id: s.id, name: s.short, needs: s.needs.filter((n) => gone.has(n)) })),
  ];
  return { ...spec, skills, known, headStart: total ? Math.round((held * 100) / total) : 0 };
}

/** The spec as this profile sees it: hand-written ones by carry-over, graph ones by skills held. */
export function fitSpec(spec: StackSpec, have: Set<string>): StackSpec {
  if (spec.fromGraph) return withoutOwned(spec, have);
  return withKnown(withProfile(forUser(spec, have), have), have);
}

/** A hand-written plan: skills already known (finished on another path) leave it too, and their
 * share of the hours adds to the carry-over head start. */
export function withKnown(spec: StackSpec, have: Set<string>): StackSpec {
  const fitted = withoutOwned(spec, have);
  if (fitted.skills.length === spec.skills.length) return spec;
  return { ...fitted, headStart: Math.min(100, spec.headStart + fitted.headStart) };
}

/** The head start a profile with these skills gets on a stack: what the gap shows too. */
export const headStartFor = (spec: StackSpec, have: Set<string>) => fitSpec(spec, have).headStart;
