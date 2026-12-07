const items = [
  { label: "You have it", dot: "bg-success" },
  { label: "Partly", dot: "bg-warning" },
  { label: "Ready to start", dot: "border-2 border-primary" },
  { label: "Locked", dot: "border border-dashed border-muted-foreground" },
];

/** The tree's states. */
export function TreeLegend() {
  return (
    <ul
      aria-label="Legend"
      className="flex flex-wrap items-center gap-x-3 gap-y-1 text-[11px] text-muted-foreground"
    >
      {items.map((i) => (
        <li key={i.label} className="flex items-center gap-1.5">
          <span aria-hidden className={`size-2 rounded-full ${i.dot}`} /> {i.label}
        </li>
      ))}
    </ul>
  );
}
