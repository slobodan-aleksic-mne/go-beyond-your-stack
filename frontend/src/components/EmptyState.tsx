import { Check } from "lucide-react";
import type { ReactNode } from "react";

type EmptyStateProps = { title: string; text: string; actions?: ReactNode; icon?: boolean };

/** A calm card for "nothing here yet" states; says what happened and what to do next. */
export function EmptyState({ title, text, actions, icon = true }: EmptyStateProps) {
  return (
    <section className="space-y-3 rounded-xl border bg-card p-6">
      {icon && (
        <span
          aria-hidden
          className="flex size-10 items-center justify-center rounded-full bg-success-soft text-success"
        >
          <Check className="size-4" />
        </span>
      )}
      <h2 className="text-lg font-semibold">{title}</h2>
      <p className="max-w-prose text-sm text-muted-foreground">{text}</p>
      {actions && <div className="flex flex-wrap gap-2 pt-1">{actions}</div>}
    </section>
  );
}
