import { ArrowRight, Plus } from "lucide-react";
import { useState } from "react";
import { useNavigate } from "react-router";
import { toast } from "sonner";

import { FallbackBanner } from "@/components/FallbackBanner";
import { Button } from "@/components/ui/button";
import type { ReviewGap } from "@/types";

import { useApproveAll, useGeneratePath } from "../api";
import { AddSkillPanel } from "./AddSkillPanel";
import { LearnForBanner } from "./LearnForBanner";
import { LearnOrder } from "./LearnOrder";
import { ReviewRow } from "./ReviewRow";
import { SkillTree } from "./SkillTree";

/** Gap for a role or project goal: skills to approve; only approved ones count toward the path. */
export function ReviewGapView({
  gap,
  onRetry,
  retrying,
}: {
  gap: ReviewGap;
  onRetry: () => void;
  retrying: boolean;
}) {
  // Opened from Experience → "Learn a skill", the add panel starts open.
  const [adding, setAdding] = useState(!!gap.learnFor);
  const approveAll = useApproveAll();
  const generate = useGeneratePath();
  const navigate = useNavigate();
  return (
    <div className="mx-auto max-w-4xl space-y-5">
      {gap.learnFor && <LearnForBanner target={gap.learnFor} />}
      <section
        aria-labelledby="quest-title"
        className="flex flex-wrap items-center gap-4 rounded-xl border bg-card p-5"
      >
        <div className="min-w-0 flex-1 space-y-2">
          <p className="flex items-center gap-2 font-mono text-[11px] text-brand">
            Your quest
            <span className="rounded-full bg-primary-soft px-2 py-0.5 font-sans text-accent-foreground">
              {gap.quest.chip}
            </span>
          </p>
          <h1 id="quest-title" className="text-xl font-semibold tracking-tight break-words">
            {gap.quest.title}
          </h1>
          <p className="text-sm text-muted-foreground">{gap.quest.text}</p>
        </div>
        <div className="space-y-1.5 sm:max-w-56 sm:text-right">
          <Button
            disabled={!gap.canGenerate || generate.isPending}
            onClick={() =>
              generate.mutate(undefined, {
                onSuccess: () => void navigate("/path"),
                onError: (e) => toast.error(e.message),
              })
            }
          >
            {generate.isPending ? "Generating…" : "Generate learning path"}
            <ArrowRight aria-hidden />
          </Button>
          <p className="text-[11px] text-muted-foreground">{gap.footer}</p>
        </div>
      </section>
      {gap.notice && (
        <FallbackBanner message={gap.notice.text} onRetry={onRetry} retrying={retrying}>
          {gap.notice.pickStack && (
            <Button
              size="sm"
              variant="outline"
              className="border-warning/60 bg-transparent text-warning"
              onClick={() => void navigate("/profile", { state: { changeGoal: "stack" } })}
            >
              Pick a stack instead
            </Button>
          )}
        </FallbackBanner>
      )}
      <SkillTree tree={gap.tree} variant="review" />
      {gap.order && <LearnOrder order={gap.order} />}
      <section aria-labelledby="review-title" className="space-y-2.5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 id="review-title" className="text-sm font-semibold">
            {gap.listTitle}
          </h2>
          <span className="flex items-center gap-3">
            <span className="font-mono text-[11px] text-muted-foreground">{gap.counts}</span>
            <Button
              size="xs"
              variant="outline"
              disabled={approveAll.isPending}
              onClick={() =>
                approveAll.mutate(
                  gap.items.filter((it) => it.status === "suggested").map((it) => it.skillId),
                )
              }
            >
              Approve all
            </Button>
          </span>
        </div>
        <ul className="space-y-2">
          {gap.items.map((it) => (
            <ReviewRow key={it.skillId} item={it} />
          ))}
        </ul>
        <Button
          size="sm"
          variant="outline"
          aria-expanded={adding}
          onClick={() => setAdding((a) => !a)}
        >
          <Plus aria-hidden /> Add skill to gap
        </Button>
        {adding && <AddSkillPanel addable={gap.addable} />}
      </section>
    </div>
  );
}
