// Mock only, deleted with the mocks. What the API does with a CV, shared by the onboarding and
// profile mocks (each passes its own mock JSON): check the file, then mark each found skill, role
// and project against what the user already has. Any accepted file returns the sample extraction.
import { depthIn } from "./parents";
import type { CvImport, CvSkill, LinkedSkill } from "@/types";
import { learnedBadge } from "./learned";

import { ApiError } from "@/api/client";
import type { StoredProject, StoredRole } from "./scenario";

type RawSkill = Omit<CvSkill, "status" | "note" | "selected" | "match"> & { match: string };
export type RawCv = {
  fileName: string;
  pages: number;
  ok: RawExtraction;
  failing: RawExtraction;
};
type RawExtraction = {
  skills: RawSkill[];
  roles: StoredRole[];
  projects: StoredProject[];
  notice: string | null;
};
type Have = { level: number; years: number | null };

const MAX_BYTES = 5 * 1024 * 1024;

/** The API's file check: type, size, not empty (422 with a message for the drop zone). */
/** The uploaded CV as the server sees it: a sample, or a file's name and size. */
export type CvSource = { kind: "sample" } | { kind: "file"; file: { name: string; size: number } };

export function cvFileName(src: CvSource, sample: string): string {
  if (src.kind === "sample") return sample;
  const f = src.file;
  const fail = (msg: string) => new ApiError(422, msg, { file: msg });
  if (!/\.(pdf|docx|txt)$/i.test(f.name)) throw fail("Upload a PDF, Word (.docx) or text file.");
  if (f.size === 0) throw fail("This file is empty.");
  if (f.size > MAX_BYTES) throw fail("Keep the file under 5 MB.");
  return f.name;
}

export const period = (from: number, to: number | null) =>
  to === null ? `${from}–Present` : to === from ? `${from}` : `${from}–${to}`;

/** A project's years; older saved projects without dates take their role's, or this year. */
export function projectYears(p: StoredProject, roles: StoredRole[]) {
  const role = roles.find((r) => r.id === p.roleId);
  const startYear = p.startYear ?? role?.startYear ?? 2026;
  const endYear = p.startYear === undefined ? (role?.endYear ?? null) : (p.endYear ?? null);
  return { startYear, endYear, period: period(startYear, endYear), current: endYear === null };
}

/** "At Shopwave" for a project built in a role; null for a side project. */
export function projectContext(p: StoredProject, roles: StoredRole[]): string | null {
  const role = roles.find((r) => r.id === p.roleId);
  if (!role) return null;
  return role.company ? `At ${role.company}` : `As ${role.title}`;
}

/** Links marked with the profile's level for each skill (null when not on the profile). */
export const linkedOf = (
  skills: { skillId: string; name: string }[],
  levels: Map<string, number>,
) =>
  skills.map((s): LinkedSkill => ({
    skillId: s.skillId,
    depth: depthIn(s.skillId, new Set(skills.map((x) => x.skillId))),
    name: s.name,
    onProfile: levels.has(s.skillId),
    level: levels.get(s.skillId) ?? null,
    learned: learnedBadge(s.skillId),
  }));

/** POST /api/v1/cv-analyses: the extraction, each item marked new or already there, new first. */
export function cvImport(
  cv: RawCv,
  mode: "ok" | "failing",
  fileName: string,
  mine: Map<string, Have>,
  savedIds: Set<string>,
): CvImport {
  const raw = cv[mode];
  const owned = new Map([...mine].map(([id, h]) => [id, h.level]));
  const skills = raw.skills.map((k): CvSkill => {
    const have = mine.get(k.skillId);
    // The keyword fallback has no levels of its own, so only the AI can suggest a higher one.
    const higher = mode === "ok" && have !== undefined && k.level > have.level;
    const status = !have ? "new" : higher ? "higher" : "on_profile";
    const years = have?.years == null ? "" : ` · ${have.years} y`;
    const more = status === "higher" ? ` · the CV suggests Lv ${k.level}` : "";
    return {
      ...k,
      match: k.match as CvSkill["match"],
      status,
      note: have ? `Already added at Lv ${have.level}${years}${more}` : null,
      selected: status === "new",
    };
  });
  // New skills first, then ones the CV rates higher, then ones already added.
  const rank = { new: 0, higher: 1, on_profile: 2 };
  skills.sort((a, b) => rank[a.status] - rank[b.status]);
  const mark = (id: string) => {
    const status = savedIds.has(id) ? ("on_profile" as const) : ("new" as const);
    return { status, selected: status === "new" };
  };
  const roles = raw.roles.map((r) => ({
    id: r.id,
    title: r.title,
    company: r.company,
    period: period(r.startYear, r.endYear),
    current: r.endYear === null,
    startYear: r.startYear,
    endYear: r.endYear,
    skills: linkedOf(r.skills, owned),
    learning: [],
    ...mark(r.id),
  }));
  const projects = raw.projects.map((p) => ({
    ...p,
    ...projectYears(p, raw.roles),
    roleId: p.roleId ?? null,
    context: projectContext(p, raw.roles),
    skills: linkedOf(p.skills, owned),
    origin: null,
    learning: [],
    ...mark(p.id),
  }));
  const n = skills.length;
  return {
    importId: `cv-${mode}`,
    fileName,
    source: mode === "ok" ? "ai" : "fallback",
    summary:
      mode === "ok"
        ? `Found ${n} skills, ${roles.length} roles and ${projects.length} projects in ${cv.pages} pages.`
        : `Found ${n} skills by keyword in ${cv.pages} pages.`,
    notice: raw.notice,
    skills,
    roles,
    projects,
  };
}
