const items = {
  stack: [
    { label: "You have it", dot: "bg-success" },
    { label: "Partly", dot: "bg-warning" },
    { label: "Ready to start", dot: "border-2 border-primary" },
    { label: "Locked", dot: "border border-dashed border-muted-foreground" },
  ],
  review: [
    { label: "You have it", dot: "bg-success" },
    { label: "In the gap", dot: "border-2 border-primary" },
    { label: "Suggested", dot: "border border-dashed border-warning" },
  ],
};

/** The tree's states: a stack goal shows progress, a role or project goal shows review. */
export function TreeLegend({ variant }: { variant: "stack" | "review" }) {
  return (
    <ul
      aria-label="Legend"
      className="flex flex-wrap items-center gap-x-3 gap-y-1 text-[11px] text-muted-foreground"
    >
      {items[variant].map((i) => (
        <li key={i.label} className="flex items-center gap-1.5">
          <span aria-hidden className={`size-2 rounded-full ${i.dot}`} /> {i.label}
        </li>
      ))}
    </ul>
  );
}
