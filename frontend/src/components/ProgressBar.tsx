import { cn } from "@/lib/utils";

type ProgressBarProps = {
  percent: number;
  label: string;
  tone?: "primary" | "success";
  className?: string;
};

/** A thin bar for a percentage the API computed. */
export function ProgressBar({ percent, label, tone = "primary", className }: ProgressBarProps) {
  return (
    <div
      role="progressbar"
      aria-label={label}
      aria-valuenow={percent}
      aria-valuemin={0}
      aria-valuemax={100}
      className={cn("h-1.5 w-full overflow-hidden rounded-full bg-border", className)}
    >
      <div
        className={cn(
          "h-full rounded-full transition-[width]",
          tone === "success" ? "bg-success" : "bg-primary",
        )}
        style={{ width: `${percent}%` }}
      />
    </div>
  );
}
