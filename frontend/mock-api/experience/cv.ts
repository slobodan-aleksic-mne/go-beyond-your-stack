// Mock CV import for a user with a profile (the shared parse is in api/mock/experience.ts). The
// API reads the text once, never stores the file, and asks the LLM for skills, roles and projects,
// each validated against the graph.
import { ApiError } from "@/api/client";
import { cvFileName, cvImport, type CvSource, type RawCv } from "../core/experience";
import { llmMode, mockRead, mockWrite } from "../core/mode";
import { scenario, updateScenario } from "../core/scenario";
import { effectiveSkills } from "../core/skillYears";
import type { CvApply, CvImport } from "@/types";

import data from "./mocks/experience.json";

const cv = data.cv as RawCv;

/** POST /api/v1/cv-analyses (multipart): at most one LLM call; nothing is written. */
export function parseCv(src: CvSource): Promise<CvImport> {
  return mockRead(() => {
    const s = scenario();
    const mine = new Map(effectiveSkills(s.skills).map((x) => [x.skillId, x]));
    const saved = new Set([...s.experience.roles, ...s.experience.projects].map((x) => x.id));
    return cvImport(cv, llmMode(), cvFileName(src, cv.fileName), mine, saved);
  }, 1400);
}

/** POST /api/v1/users/{user_id}/cv-imports: the ticked items in one transaction; levels never drop. */
export function applyCv(apply: CvApply): Promise<void> {
  return mockWrite(() => {
    const raw = cv[apply.importId === "cv-failing" ? "failing" : "ok"];
    const bad = apply.skills.find((k) => k.level < 1 || k.level > 5 || k.years < 0 || k.years > 60);
    if (bad) throw new ApiError(422, "Levels go from 1 to 5 and years from 0 to 60.");
    const s = scenario();
    const found = new Map(raw.skills.map((k) => [k.skillId, k]));
    const picked = new Map(apply.skills.map((k) => [k.skillId, k]));
    const updated = s.skills.map((x) => {
      const p = picked.get(x.skillId);
      return p ? { ...x, level: Math.max(x.level, p.level), years: p.years } : x;
    });
    const owned = new Set(s.skills.map((x) => x.skillId));
    const added = apply.skills.flatMap((k) => {
      const f = found.get(k.skillId);
      if (!f || owned.has(k.skillId)) return [];
      return [{ ...k, name: f.name, category: f.category, source: "profile" as const }];
    });
    const e = s.experience;
    const has = new Set([...e.roles, ...e.projects].map((x) => x.id));
    const roles = raw.roles.filter((r) => apply.roleIds.includes(r.id) && !has.has(r.id));
    const projects = raw.projects.filter((p) => apply.projectIds.includes(p.id) && !has.has(p.id));
    updateScenario({
      skills: [...updated, ...added],
      experience: {
        roles: [...e.roles, ...roles],
        projects: [...e.projects, ...projects],
        importedFrom: roles.length + projects.length ? apply.fileName : e.importedFrom,
      },
    });
  });
}
