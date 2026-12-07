// Mock only. "Built in" for a project: the user's roles, newest first, then "a side project".
import { scenario } from "../core/scenario";
import type { SelectOption } from "@/types";

/** The value "side" stands for a project built outside any role. */
export function roleOptions(): SelectOption[] {
  const roles = [...scenario().experience.roles].sort(
    (a, b) => (b.endYear ?? 9999) - (a.endYear ?? 9999) || b.startYear - a.startYear,
  );
  return [
    ...roles.map((r) => ({
      value: r.id,
      label: r.company ? `${r.title} · ${r.company}` : r.title,
    })),
    { value: "side", label: "A side project (no role)" },
  ];
}
