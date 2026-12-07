import { ArrowRight } from "lucide-react";
import { Link } from "react-router";

import { DistanceBadge } from "@/components/DistanceBadge";
import { ProgressBar } from "@/components/ProgressBar";
import { ProgressRing } from "@/components/ProgressRing";
import { Button } from "@/components/ui/button";
import type { StackGap } from "@/types";

type QuestHeaderProps = { gap: StackGap; generating: boolean; onGenerate: () => void };

/** Your quest: head start, quest XP and estimate (all from the API), and the one primary action. */
export function QuestHeader({ gap, generating, onGenerate }: QuestHeaderProps) {
  const q = gap.quest;
  return (
    <section
      aria-labelledby="quest-title"
      className="flex flex-wrap items-center gap-x-8 gap-y-4 rounded-xl border bg-card p-5"
    >
      <div className="min-w-0 flex-[1_1_16rem] space-y-1.5">
        <p className="font-mono text-[11px] text-brand">Your quest</p>
        {q.goalLabel && (
          <p className="w-fit max-w-full truncate rounded-full border bg-surface-low px-2 py-0.5 text-xs">
            {q.goalLabel}
          </p>
        )}
        <h1 id="quest-title" className="text-xl font-semibold tracking-tight">
          {q.title}
        </h1>
        <p className="flex flex-wrap items-center gap-2 text-xs text-muted-foreground">
          <DistanceBadge distance={q.tier} label={q.tierLabel} /> {q.estimate}
        </p>
      </div>
      <div className="flex items-center gap-2.5">
        <ProgressRing percent={q.headStart} label={`${q.headStart}% head start`} />
        <p className="text-xs leading-tight">
          <span className="block text-sm font-semibold">{q.headStart}%</span>
          <span className="text-muted-foreground">
            Head start from
            <br />
            what you know
          </span>
        </p>
      </div>
      <div className="w-full space-y-1.5 sm:w-44">
        <p className="flex justify-between text-xs">
          <span className="font-medium">Quest XP</span>
          <span className="font-mono text-muted-foreground">
            {q.xpEarned} / {q.xpTotal} XP
          </span>
        </p>
        <ProgressBar percent={q.xpPercent} label="Quest XP earned" />
        <p className="text-[11px] text-muted-foreground">10 XP per study hour</p>
      </div>
      {gap.action === "generate" ? (
        <Button onClick={onGenerate} disabled={generating}>
          {generating ? "Generating…" : "Generate learning path"} <ArrowRight aria-hidden />
        </Button>
      ) : (
        <Button asChild>
          <Link to="/path">
            Continue my path <ArrowRight aria-hidden />
          </Link>
        </Button>
      )}
    </section>
  );
}
