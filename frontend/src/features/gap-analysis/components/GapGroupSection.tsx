import type { GapGroup } from "@/types";

import { SuggestionRow } from "./SuggestionRow";

type GapGroupSectionProps = { userId: string; group: GapGroup };

export function GapGroupSection({ userId, group }: GapGroupSectionProps) {
  const headingId = `gap-group-${group.id}`;
  return (
    <section aria-labelledby={headingId} className="space-y-3">
      <div>
        <h2 id={headingId} className="text-lg font-semibold">
          {group.title}
        </h2>
        <p className="text-sm text-muted-foreground">{group.description}</p>
      </div>
      {group.items.length === 0 ? (
        <p className="rounded-lg border border-dashed p-4 text-sm text-muted-foreground">
          Nothing here yet.
        </p>
      ) : (
        <ul className="space-y-3">
          {group.items.map((item) => (
            <SuggestionRow key={item.skillId} userId={userId} item={item} />
          ))}
        </ul>
      )}
    </section>
  );
}
