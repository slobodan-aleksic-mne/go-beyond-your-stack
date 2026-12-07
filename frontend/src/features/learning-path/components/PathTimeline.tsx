import { Check, Flag, Lock, Play } from "lucide-react";
import { useEffect, useRef } from "react";

import { cn } from "@/lib/utils";
import type { TimelineItem } from "@/types";

const DOT: Record<TimelineItem["state"], { Icon: typeof Check; className: string }> = {
  known: { Icon: Check, className: "bg-success/15 text-success" },
  done: { Icon: Check, className: "bg-success text-white" },
  current: { Icon: Play, className: "bg-primary text-primary-foreground ring-4 ring-primary/20" },
  locked: { Icon: Lock, className: "border border-dashed bg-card text-muted-foreground" },
  goal: { Icon: Flag, className: "bg-primary-soft text-brand" },
};

type PathTimelineProps = { items: TimelineItem[]; onOpen: (skillId: string) => void };

/** The API's timeline: what the user already has that leads here, root first, then the path's
 * steps and the capstone. A step opens on click; the line is filled up to where they are. */
export function PathTimeline({ items, onOpen }: PathTimelineProps) {
  const reached = items.findLastIndex((i) => i.state !== "locked" && i.state !== "goal");
  const list = useRef<HTMLOListElement>(null);
  // Opens scrolled to where the user is (sideways only, the page does not move).
  useEffect(() => {
    const el = list.current;
    const at = el?.children[Math.max(reached, 0)] as HTMLElement | undefined;
    if (el && at) el.scrollLeft = at.offsetLeft - el.clientWidth / 2 + at.offsetWidth / 2;
  }, [reached, items.length]);
  return (
    <section aria-labelledby="timeline-title" className="space-y-3 rounded-xl border bg-card p-4">
      <h2 id="timeline-title" className="text-sm font-semibold">
        Your timeline
      </h2>
      <ol ref={list} className="relative flex snap-x overflow-x-auto pb-2">
        {items.map((item, i) => {
          const { Icon, className } = DOT[item.state];
          const label = i === 0 || items[i - 1]?.group !== item.group ? item.group : "";
          const body = (
            <>
              <span
                aria-hidden
                className={cn("z-10 grid size-7 place-items-center rounded-full", className)}
              >
                <Icon className="size-3.5" />
              </span>
              <span
                title={item.name}
                className="mt-1.5 line-clamp-2 block font-mono text-[11px] font-medium"
              >
                {item.name}
              </span>
              <span className="block text-[11px] text-muted-foreground">{item.caption}</span>
            </>
          );
          return (
            <li
              key={item.id}
              className="relative flex w-28 shrink-0 snap-start flex-col items-center text-center"
            >
              <span className="mb-1 h-4 font-mono text-[10px] text-brand uppercase">{label}</span>
              {/* The line to the next point: filled up to the current step. */}
              {i < items.length - 1 && (
                <span
                  aria-hidden
                  className={cn(
                    "absolute top-[34px] left-1/2 h-0.5 w-full",
                    i < reached ? "bg-success/60" : "bg-border",
                  )}
                />
              )}
              {item.isStep ? (
                <button
                  type="button"
                  onClick={() => onOpen(item.id)}
                  className="flex flex-col items-center rounded-lg px-1 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
                >
                  {body}
                </button>
              ) : (
                <div className="flex flex-col items-center px-1">{body}</div>
              )}
            </li>
          );
        })}
      </ol>
    </section>
  );
}
