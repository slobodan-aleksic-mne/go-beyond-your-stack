import type { CustomSkillDraft } from "@/types";

/** What the AI's draft adds beyond the editable fields: where the skill fits, what comes first,
 * and how it maps to what the user knows. */
export function CustomSkillDraftCard({ draft }: { draft: CustomSkillDraft }) {
  return (
    <dl className="grid gap-x-4 gap-y-2 rounded-lg bg-surface-low p-3 text-xs sm:grid-cols-[7rem_1fr]">
      <dt className="font-medium">Where it fits</dt>
      <dd className="text-muted-foreground">
        <span className="font-mono text-foreground">{draft.placement.label}</span> ·{" "}
        {draft.placement.reason}
      </dd>
      {draft.prerequisites.length > 0 && (
        <>
          <dt className="font-medium">Learn first</dt>
          <dd className="space-y-0.5 text-muted-foreground">
            {draft.prerequisites.map((p) => (
              <p key={p.skillId}>
                <span className="font-mono text-foreground">{p.name}</span> · {p.reason}
              </p>
            ))}
          </dd>
        </>
      )}
      <dt className="font-medium">Transfer note</dt>
      <dd className="text-muted-foreground">{draft.transferNote}</dd>
    </dl>
  );
}
