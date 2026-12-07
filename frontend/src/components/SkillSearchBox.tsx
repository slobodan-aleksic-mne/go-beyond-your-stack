import { useId, useState } from "react";

import { skillKey } from "@/lib/skillKey";
import type { SelectOption, SkillOption } from "@/types";

import { SearchSelect } from "./SearchSelect";

type SkillSearchBoxProps = {
  placeholder: string;
  results: SkillOption[] | undefined;
  onQuery: (query: string) => void;
  onPick: (skill: SkillOption) => void;
  pending?: boolean;
  error?: Error | null;
};

/** A skill row as the dropdown shows it: the API's chain ("JavaScript / TypeScript / Angular"),
 * its category on the right, or the "create custom" row. */
const optionOf = (r: SkillOption): SelectOption => ({
  value: skillKey(r),
  label: r.custom
    ? `Create custom skill “${r.name}”`
    : (r.chain ?? [...(r.parents ?? []).map((p) => p.name), r.name].join(" / ")),
  hint: [r.category, r.learned?.label, r.unavailable].filter(Boolean).join(" · "),
  disabled: !!r.unavailable,
});

/** Every skill search (onboarding, Profile, role and project links, the gap): the one dropdown,
 * fed by the API's skill search instead of a paged list, with a search-box trigger. */
export function SkillSearchBox({
  placeholder,
  results,
  onQuery,
  onPick,
  ...rest
}: SkillSearchBoxProps) {
  const id = useId();
  const [typed, setTyped] = useState(false);
  return (
    <SearchSelect
      id={id}
      value=""
      placeholder={placeholder}
      searchTrigger
      source={{
        // Typing again before the API answers keeps the earlier rows; none until the first answer.
        items: results?.map(optionOf),
        pending: (rest.pending ?? false) && typed,
        error: rest.error ?? null,
        onSearch: (text) => {
          setTyped(text.trim().length > 0);
          onQuery(text);
        },
      }}
      onChange={(key) => {
        const skill = results?.find((r) => skillKey(r) === key);
        if (skill) onPick(skill);
      }}
    />
  );
}
