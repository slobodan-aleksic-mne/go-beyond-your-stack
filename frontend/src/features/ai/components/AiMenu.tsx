import { Popover } from "radix-ui";
import { useState } from "react";

import { AiStatusChip } from "@/components/AiStatusChip";

import { useAiStatus } from "../api";
import { AiSwitch } from "./AiSwitch";

/** The header's AI chip: its status, and a small menu with the AI assistance switch. */
export function AiMenu({ userId }: { userId: string }) {
  const status = useAiStatus(userId);
  const [open, setOpen] = useState(false);
  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger asChild>
        <AiStatusChip status={status.data} open={open} />
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content
          align="end"
          sideOffset={8}
          className="z-50 w-80 rounded-xl border bg-popover p-3 text-popover-foreground shadow-md"
        >
          <AiSwitch userId={userId} />
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}
