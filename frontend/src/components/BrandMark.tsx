import { Link } from "react-router";

/** The product mark: a stack of blocks whose top block steps out of it ("go beyond your stack"),
 * with the two-line wordmark; links home. */
export function BrandMark() {
  return (
    <Link
      to="/"
      className="flex shrink-0 items-center gap-2.5 rounded-md focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
    >
      <span
        aria-hidden
        className="flex size-9 items-center justify-center rounded-xl bg-foreground text-background"
      >
        <svg viewBox="0 0 24 24" className="size-6">
          <rect x="3" y="16" width="12" height="4.5" rx="1.6" fill="currentColor" />
          <rect x="3" y="10" width="12" height="4.5" rx="1.6" fill="currentColor" opacity="0.6" />
          <rect x="9" y="3.5" width="12" height="4.5" rx="1.6" className="fill-primary" />
        </svg>
      </span>
      <span className="hidden flex-col leading-none min-[400px]:flex">
        <span className="text-[15px] font-semibold tracking-[0.08em] uppercase">Go beyond</span>
        <span className="mt-0.5 text-[11px] font-semibold tracking-[0.1em] text-brand uppercase">
          your stack
        </span>
      </span>
    </Link>
  );
}
