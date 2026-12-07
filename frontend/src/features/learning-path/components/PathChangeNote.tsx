import { GitBranch } from "lucide-react";
import { Link } from "react-router";

/** On Path after a new version: points to Progress, which says what it means for the user. */
export function PathChangeNote({ text }: { text: string }) {
  return (
    <div
      role="status"
      className="flex flex-wrap items-center gap-2 rounded-xl border border-primary bg-primary-soft/40 px-4 py-2.5 text-sm"
    >
      <GitBranch aria-hidden className="size-4 text-brand" />
      <span className="flex-1">{text}</span>
      <Link to="/progress" className="font-medium text-brand hover:underline">
        What it means for your progress
      </Link>
    </div>
  );
}
