// The CV import: what the parse found, what the user ticks, and the uploaded file.
import type { ContentSource } from "./content-source";
import type { ExperienceProject, ExperienceRole } from "./experience";

/** How a CV skill relates to the profile: new, already there, or the CV suggests more. */
export type CvSkillStatus = "new" | "on_profile" | "higher";

/** One skill the CV import found, with the evidence it found it in. */
export type CvSkill = {
  skillId: string;
  name: string;
  category: string;
  level: number;
  years: number;
  /** Where the CV shows it, e.g. "Shopwave 2021–now · Order API". */
  evidence: string;
  status: CvSkillStatus;
  /** e.g. "On your profile at Lv 4 · 6 y"; null for a new skill. */
  note: string | null;
  /** How it matched: an alias, the graph, or a custom skill (not in the graph). */
  match: "alias" | "graph" | "custom";
  /** Ticked when the review opens. */
  selected: boolean;
};

type Reviewed = { status: "new" | "on_profile"; selected: boolean };
export type CvRole = Omit<ExperienceRole, "projects"> & Reviewed;
export type CvProject = ExperienceProject & Reviewed;

/** POST /api/v1/cv-analyses → what the CV shows, ready to review. Nothing is saved yet. */
export type CvImport = {
  importId: string;
  fileName: string;
  /** "ai" when the model read the CV; "fallback" when only keywords matched the graph. */
  source: ContentSource;
  /** One line under the title, e.g. "Found 9 skills, 2 roles and 2 projects in 2 pages." */
  summary: string;
  /** Shown when the fallback ran, e.g. why roles are missing. */
  notice: string | null;
  skills: CvSkill[];
  roles: CvRole[];
  projects: CvProject[];
};

/** What the user ticked, with their level and years; applied in one transaction. */
export type CvApply = {
  importId: string;
  fileName: string;
  skills: { skillId: string; level: number; years: number }[];
  roleIds: string[];
  projectIds: string[];
};

/** The file the user picked, or the bundled sample CV. */
export type CvSourceFile = { kind: "file"; file: File } | { kind: "sample" };
