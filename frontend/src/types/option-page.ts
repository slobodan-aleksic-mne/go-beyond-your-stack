/** One choice in a dropdown, as the API lists it. */
export type SelectOption = {
  value: string;
  label: string;
  /** Optional lines under the label (a "rich" SearchSelect shows them): what it is, then detail. */
  description?: string;
  detail?: string;
  /** Short text on the right, e.g. "Far · 35% head start". */
  hint?: string;
  /** 1 for an option listed under the one before it (a framework under its language). */
  depth?: number;
  /** Listed greyed out and not pickable (its hint says why). */
  disabled?: boolean;
};

/** One page of a dropdown's options (GET …?q=&cursor=&limit=); `nextCursor` is null on the last. */
export type OptionPage = { items: SelectOption[]; nextCursor: string | null; total: number };

/** A paged list of any item: `{ items, nextCursor, total }` (backend/DTOS.md `<Entity>Page`). */
export type OptionPageOf<T> = { items: T[]; nextCursor: string | null; total: number };
