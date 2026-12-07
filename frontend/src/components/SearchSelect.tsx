import { Popover } from "radix-ui";
import { useCallback, useId, useRef, useState } from "react";

import { useOptionPages } from "@/api/useOptionPages";
import { useListKeys } from "@/hooks/useListKeys";
import type { SelectOption } from "@/types";

import { SearchSelectTrigger } from "./SearchSelectTrigger";
import { RICH_ROW, ROW, VirtualOptionList } from "./VirtualOptionList";

/** Options the caller searches itself (skill searches): its results for the typed text. */
export type SearchSource = {
  items: SelectOption[] | undefined;
  pending: boolean;
  error: Error | null;
  onSearch: (text: string) => void;
};

type SearchSelectProps = {
  id: string;
  name?: string; // For screen readers, when no visible <Label> names it.
  /** The paged options endpoint, e.g. /api/job-titles; the API searches and pages. */
  url?: string;
  /** Instead of `url`: options from a search the caller runs (no paging). */
  source?: SearchSource;
  value: string;
  /** The chosen option's text, shown before its page is loaded. */
  selectedLabel?: string;
  placeholder: string;
  onChange: (value: string, option: SelectOption) => void;
  invalid?: boolean;
  disabled?: boolean;
  /** Taller rows that show each option's description and detail lines. */
  rich?: boolean;
  /** A search box that adds something (a skill): search icon, no chosen value shown. */
  searchTrigger?: boolean;
};

/** The one dropdown of the app: searchable, keyboard driven, only the rows in view rendered.
 * Per place: a paged `url` or a caller's `source`, `rich` rows, a `searchTrigger`. */
export function SearchSelect(props: SearchSelectProps) {
  const { id, url, source, value, selectedLabel, placeholder, onChange, invalid, disabled } = props;
  const { rich, searchTrigger } = props;
  const row = rich ? RICH_ROW : ROW;
  const [open, setOpen] = useState(false);
  const [text, setText] = useState("");
  const [active, setActive] = useState(0);
  const [scrollTop, setScrollTop] = useState(0);
  const listRef = useRef<HTMLUListElement>(null);
  const listId = useId();
  const pages = useOptionPages(url ?? "", text, open && !!url);
  const items = (source ? source.items : pages.data?.pages.flatMap((p) => p.items)) ?? [];
  const pending = source ? source.pending && !source.items : pages.isPending;
  const error = source ? source.error : pages.error;
  const { isFetchingNextPage, fetchNextPage } = pages;
  const hasNextPage = !source && pages.hasNextPage;
  const loadMore = useCallback(() => void fetchNextPage(), [fetchNextPage]);

  const search = (next: string) => {
    setText(next);
    source?.onSearch(next);
  };
  const reset = (next: boolean) => {
    setOpen(next);
    search("");
    setActive(0);
    setScrollTop(0);
  };
  const pick = (o: SelectOption | undefined) => {
    if (!o || o.disabled) return;
    onChange(o.value, o);
    reset(false);
  };
  const onKey = useListKeys({
    count: items.length,
    active,
    setActive,
    row,
    listRef,
    onEnter: () => pick(items[active]),
  });

  return (
    <Popover.Root open={open} onOpenChange={reset}>
      <Popover.Trigger asChild disabled={disabled}>
        <SearchSelectTrigger
          id={id}
          name={props.name}
          label={searchTrigger ? undefined : selectedLabel}
          placeholder={placeholder}
          open={open}
          listId={listId}
          invalid={invalid}
          search={searchTrigger}
        />
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content
          align="start"
          sideOffset={4}
          className="z-50 w-(--radix-popover-trigger-width) rounded-md border bg-popover p-1 text-popover-foreground shadow-md"
        >
          <input
            autoFocus
            aria-label={props.name ? `Search: ${props.name}` : "Search"}
            aria-controls={listId}
            aria-activedescendant={items[active] ? `${listId}-${active}` : undefined}
            value={text}
            placeholder="Type to search"
            onChange={(e) => {
              search(e.target.value);
              setActive(0);
              setScrollTop(0);
              if (listRef.current) listRef.current.scrollTop = 0;
            }}
            onKeyDown={onKey}
            className="mb-1 h-8 w-full rounded-sm border border-input bg-transparent px-2 text-sm outline-none focus-visible:border-ring"
          />
          {pending ? (
            <p className="px-2 py-1.5 text-sm text-muted-foreground">Loading…</p>
          ) : error ? (
            <p className="px-2 py-1.5 text-sm text-danger">
              Couldn't load the options. {error.message}
            </p>
          ) : items.length ? (
            <VirtualOptionList
              listId={listId}
              row={row}
              listRef={listRef}
              items={items}
              value={value}
              active={active}
              scrollTop={scrollTop}
              hasMore={hasNextPage}
              loadingMore={isFetchingNextPage}
              onScroll={setScrollTop}
              onNeedMore={loadMore}
              onHover={setActive}
              onPick={pick}
            />
          ) : (
            <p className="px-2 py-1.5 text-sm text-muted-foreground">
              {text.trim() ? `Nothing matches “${text}”` : "Type to search"}
            </p>
          )}
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}
