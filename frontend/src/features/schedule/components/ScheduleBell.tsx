import { Bell, CalendarCheck } from "lucide-react";
import { Popover } from "radix-ui";
import { useState } from "react";
import { Link } from "react-router";

import { Button } from "@/components/ui/button";

import { useScheduleStatus } from "../api";
import { BehindNotice } from "./BehindNotice";

/** Header bell: a dot when the API says you're behind your study plan; opens the notice. */
export function ScheduleBell({ userId }: { userId: string }) {
  const [open, setOpen] = useState(false);
  const q = useScheduleStatus(userId);
  const behind = q.data?.behind ?? null;
  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger asChild>
        <Button
          size="icon-sm"
          variant="ghost"
          className="relative rounded-full"
          aria-label={behind ? "Notifications: 1 new" : "Notifications"}
        >
          <Bell aria-hidden />
          {behind && (
            <span
              aria-hidden
              className="absolute top-1 right-1 size-2 rounded-full bg-warning ring-2 ring-card"
            />
          )}
        </Button>
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content
          align="end"
          sideOffset={8}
          className="z-50 w-80 space-y-2 rounded-xl border bg-popover p-3 text-popover-foreground shadow-lg"
        >
          <p className="text-xs font-semibold tracking-wide text-muted-foreground uppercase">
            Notifications
          </p>
          {behind ? (
            <BehindNotice
              userId={userId}
              behind={behind}
              extra={
                <Button size="sm" variant="outline" asChild onClick={() => setOpen(false)}>
                  <Link to="/path#study-plan">Raise my hours</Link>
                </Button>
              }
            />
          ) : q.data?.finish ? (
            <p className="flex items-start gap-2 text-sm">
              <CalendarCheck aria-hidden className="mt-0.5 size-4 shrink-0 text-success" />
              <span>
                You're on track: you finish {q.data.finish.date}.
                <span className="block text-xs text-muted-foreground">{q.data.finish.text}</span>
              </span>
            </p>
          ) : (
            <p className="text-sm text-muted-foreground">Nothing new.</p>
          )}
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}
