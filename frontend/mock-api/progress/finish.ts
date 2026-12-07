// Mock only. When the last step of a role or project path is done, the goal joins the user's
// experience: a project linked to the skills the path taught (once; later edits are the user's).
import { scenario, updateScenario, type StoredProject } from "../core/scenario";
import { activeStack } from "../core/stacks/session";
import { stepsOf } from "../core/stacks/spec";

const THIS_YEAR = 2026;

/** Adds the finished goal to Experience → Projects; a no-op until the path is complete. `at` is
 * the finishing moment (only the last "mark done" knows it; a later read leaves it unset). */
export function recordFinishedGoal(at?: string): void {
  const s = scenario();
  const a = activeStack();
  const meta = s.goalMeta;
  if (!a) return;
  const steps = stepsOf(a.spec);
  if (a.done < steps.length) return;
  // A stack goal is remembered as learned; a role or project becomes a project below.
  if (!meta) {
    if (!(s.finishedStacks ?? []).includes(a.key))
      updateScenario({ finishedStacks: [...(s.finishedStacks ?? []), a.key] });
    if (!s.finishedAt?.[a.key])
      updateScenario({ finishedAt: { ...s.finishedAt, [a.key]: at ?? new Date().toISOString() } });
    return;
  }
  const id = `path-${a.key}-${meta.type}`;
  const had = s.experience.projects.find((p) => p.id === id);
  if (had) {
    // Saved before the marker existed: mark it now.
    if (!had.fromPath) {
      const projects = s.experience.projects.map((p) =>
        p.id === id ? { ...p, fromPath: true } : p,
      );
      updateScenario({ experience: { ...s.experience, projects } });
    }
    return;
  }
  const skills = steps.flatMap((x) => (x.skill ? [{ skillId: x.id, name: x.short }] : []));
  const name = meta.type === "role" ? `Learning path: ${meta.title}` : meta.title;
  const project: StoredProject = {
    id,
    name: name.replace(/\s+/g, " ").trim().slice(0, 80),
    // The "Learning path" badge says where it came from; the summary is the user's to write.
    summary: "",
    roleId: null,
    startYear: THIS_YEAR,
    endYear: THIS_YEAR,
    skills,
    fromPath: true,
  };
  updateScenario({
    experience: { ...s.experience, projects: [...s.experience.projects, project] },
  });
}
