import type { CodeSample } from "@/types";

/** Two code samples side by side (stacked on phones). Rendered as plain text. */
export function CodeCompare({ from, to }: { from: CodeSample; to: CodeSample }) {
  return (
    <div className="grid gap-2 sm:grid-cols-2">
      {[from, to].map((sample) => (
        <figure
          key={sample.label}
          className="min-w-0 overflow-hidden rounded-md border bg-surface-lowest"
        >
          <figcaption className="border-b px-3 py-1.5 font-mono text-[11px] text-muted-foreground">
            {sample.label}
          </figcaption>
          <pre className="overflow-x-auto p-3 font-mono text-xs leading-relaxed">
            <code>{sample.code}</code>
          </pre>
        </figure>
      ))}
    </div>
  );
}
