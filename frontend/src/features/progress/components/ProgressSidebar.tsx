import { BadgeList } from "@/components/BadgeList";
import { ProgressBar } from "@/components/ProgressBar";
import { ProgressRing } from "@/components/ProgressRing";
import type { ProgressView } from "@/types";

import { ChangeGoalCard } from "./ChangeGoalCard";

const subhead = "flex justify-between text-xs font-medium";

/** One progress card (steps, XP, badges, level changes) and the goal card; all derived by the API. */
export function ProgressSidebar({ view, userId }: { view: ProgressView; userId: string }) {
  const s = view.stats;
  return (
    <div className="space-y-4">
      <section aria-labelledby="your-progress" className="space-y-4 rounded-xl border bg-card p-4">
        <h2 id="your-progress" className="text-sm font-semibold">
          Your progress
        </h2>
        <div className="flex items-center gap-3">
          <ProgressRing
            percent={s.stepsPercent}
            label={`${s.stepsDone} of ${s.stepsTotal} steps done`}
            size={52}
          />
          <p>
            <span className="block font-mono text-base font-semibold">
              {s.stepsDone} / {s.stepsTotal}
            </span>
            <span className="text-xs text-muted-foreground">steps done · {s.hoursText}</span>
          </p>
        </div>
        <div className="space-y-1.5">
          <p className={subhead}>
            Quest XP
            <span className="font-mono font-normal text-muted-foreground">
              {s.xpEarned} / {s.xpTotal}
            </span>
          </p>
          <ProgressBar percent={s.xpPercent} label="Quest XP earned" />
        </div>
        <div className="space-y-2 border-t pt-3">
          <h3 id="badges-title" className={subhead}>
            Badges
            <span className="font-mono font-normal text-muted-foreground">
              {view.badges.earned} of {view.badges.total}
            </span>
          </h3>
          <BadgeList badges={view.badges.items} />
        </div>
        <div className="space-y-1.5 border-t pt-3">
          <h3 id="level-changes" className={subhead}>
            Level changes
          </h3>
          {view.levelChanges.length === 0 ? (
            <p className="text-xs text-muted-foreground">
              None yet. Your levels change only when you set them after a step.
            </p>
          ) : (
            <ul className="space-y-1">
              {view.levelChanges.map((l) => (
                <li key={l.name} className="flex justify-between gap-2 font-mono text-[11px]">
                  <span>{l.name}</span>
                  <span className="text-muted-foreground">
                    {l.change} · {l.when}
                  </span>
                </li>
              ))}
            </ul>
          )}
        </div>
      </section>
      {view.canChangeGoal && <ChangeGoalCard userId={userId} />}
    </div>
  );
}
