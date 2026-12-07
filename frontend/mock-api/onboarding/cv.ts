// Mock CV import during onboarding, before the user exists: the parse marks what the draft
// already has, and "apply" returns the new draft. Nothing is stored until POST /api/v1/users.
import { ApiError } from "@/api/client";
import { cvFileName, cvImport, type CvSource, type RawCv } from "../core/experience";
import { llmMode, mockRead, mockWrite } from "../core/mode";
import type { StoredProject, StoredRole } from "../core/scenario";
import type { CvApply, CvImport, OnboardingDraft } from "@/types";

import data from "./mocks/cv.json";

const cv = data.cv as RawCv;

/** POST /api/v1/cv-analyses with the draft's skills, so it can mark what is already added. */
export function parseDraftCv(src: CvSource, draft: OnboardingDraft): Promise<CvImport> {
  return mockRead(() => {
    const mine = new Map(draft.skills.map((s) => [s.skillId, s]));
    const saved = new Set([...(draft.cv?.roleIds ?? []), ...(draft.cv?.projectIds ?? [])]);
    return cvImport(cv, llmMode(), cvFileName(src, cv.fileName), mine, saved);
  }, 1400);
}

/** POST /api/v1/cv-applications: the ticked items merged into the draft; levels never drop. */
export function applyDraftCv({
  draft,
  apply,
}: {
  draft: OnboardingDraft;
  apply: CvApply;
}): Promise<OnboardingDraft> {
  return mockWrite(() => {
    const bad = apply.skills.find((k) => k.level < 1 || k.level > 5 || k.years < 0 || k.years > 60);
    if (bad) throw new ApiError(422, "Levels go from 1 to 5 and years from 0 to 60.");
    const raw = cv[apply.importId === "cv-failing" ? "failing" : "ok"];
    const names = new Map(raw.skills.map((k) => [k.skillId, k.name]));
    const picked = new Map(apply.skills.map((k) => [k.skillId, k]));
    const kept = draft.skills.map((s) => {
      const p = picked.get(s.skillId);
      return p ? { ...s, level: Math.max(s.level, p.level), years: p.years } : s;
    });
    const owned = new Set(draft.skills.map((s) => s.skillId));
    const added = apply.skills
      .filter((k) => !owned.has(k.skillId) && names.has(k.skillId))
      .map((k) => ({ ...k, name: names.get(k.skillId) ?? k.skillId }));
    const prev = draft.cv;
    return {
      ...draft,
      skills: [...kept, ...added],
      cv: {
        importId: apply.importId,
        fileName: apply.fileName,
        roleIds: [...new Set([...(prev?.roleIds ?? []), ...apply.roleIds])],
        projectIds: [...new Set([...(prev?.projectIds ?? []), ...apply.projectIds])],
      },
    };
  });
}

/** The roles and projects a draft ticked, as POST /api/v1/users stores them. */
export function draftExperience(draft: OnboardingDraft): {
  roles: StoredRole[];
  projects: StoredProject[];
  importedFrom: string | null;
} {
  const c = draft.cv;
  if (!c) return { roles: [], projects: [], importedFrom: null };
  const roles = cv.ok.roles.filter((r) => c.roleIds.includes(r.id));
  const projects = cv.ok.projects.filter((p) => c.projectIds.includes(p.id));
  return { roles, projects, importedFrom: roles.length + projects.length ? c.fileName : null };
}

/** e.g. " · from your CV: 2 roles, 1 project" for the Skills step summary. */
export function cvSummary(draft: OnboardingDraft): string {
  const r = draft.cv?.roleIds.length ?? 0;
  const p = draft.cv?.projectIds.length ?? 0;
  if (!r && !p) return "";
  const parts = [
    r && `${r} ${r === 1 ? "role" : "roles"}`,
    p && `${p} ${p === 1 ? "project" : "projects"}`,
  ];
  return ` · from your CV: ${parts.filter(Boolean).join(", ")}`;
}
