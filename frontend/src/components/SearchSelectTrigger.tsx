import { ChevronDownIcon, Search } from "lucide-react";
import type { ComponentProps } from "react";

import { cn } from "@/lib/utils";

type SearchSelectTriggerProps = ComponentProps<"button"> & {
  /** What it chooses, for screen readers; none when a visible <Label> names it. */
  name?: string;
  label: string | undefined;
  placeholder: string;
  open: boolean;
  listId: string;
  invalid?: boolean;
  /** A search box that adds (a skill), not a choice: a search icon, never a chosen value. */
  search?: boolean;
};

/** The closed dropdown: the chosen option (or the placeholder) and a chevron or search icon. */
export function SearchSelectTrigger(props: SearchSelectTriggerProps) {
  const { name, label, placeholder, open, listId, invalid, search, className, ...rest } = props;
  return (
    <button
      {...rest}
      type="button"
      role="combobox"
      aria-expanded={open}
      aria-controls={listId}
      aria-invalid={invalid}
      aria-label={search ? placeholder : name && (label ? `${name}: ${label}` : name)}
      className={cn(
        "flex h-9 w-full items-center gap-2 rounded-md border border-input px-3 py-2 text-left text-sm shadow-xs outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive dark:bg-input/30",
        search ? "bg-surface-low" : "justify-between bg-transparent",
        className,
      )}
    >
      {search && <Search aria-hidden className="size-4 shrink-0 text-muted-foreground" />}
      <span className={cn("flex-1 truncate", !label && "text-muted-foreground")}>
        {label ?? placeholder}
      </span>
      {!search && <ChevronDownIcon aria-hidden className="size-4 shrink-0 opacity-50" />}
    </button>
  );
}
