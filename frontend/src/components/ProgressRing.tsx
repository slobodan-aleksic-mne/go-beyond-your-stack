/** A ring for a percentage the API computed (head start, steps done). */
export function ProgressRing({
  percent,
  label,
  size = 44,
}: {
  percent: number;
  label: string;
  size?: number;
}) {
  const r = 16;
  const c = 2 * Math.PI * r;
  return (
    <svg
      role="img"
      aria-label={label}
      viewBox="0 0 40 40"
      width={size}
      height={size}
      className="shrink-0 -rotate-90"
    >
      <circle cx="20" cy="20" r={r} fill="none" strokeWidth="4" className="stroke-border" />
      <circle
        cx="20"
        cy="20"
        r={r}
        fill="none"
        strokeWidth="4"
        strokeLinecap="round"
        className="stroke-success"
        strokeDasharray={`${(percent / 100) * c} ${c}`}
      />
    </svg>
  );
}
