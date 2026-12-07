import { Plus } from "lucide-react";
import type { ReactNode } from "react";

import { Button } from "@/components/ui/button";

type ExperienceGroupProps = {
  title: string;
  /** The add link; absent for a list the app fills (Stacks learned). */
  add?: { label: string; onClick: () => void };
  note?: string;
  children: ReactNode;
};

/** A titled list (Roles & Experience, Projects Built) with its add link. */
export function ExperienceGroup(props: ExperienceGroupProps) {
  return (
    <div className="space-y-2">
      <div className="flex items-center justify-between gap-2">
        <h3 className="text-sm font-medium">{props.title}</h3>
        {props.add && (
          <Button size="xs" variant="ghost" className="text-brand" onClick={props.add.onClick}>
            <Plus aria-hidden /> {props.add.label}
          </Button>
        )}
      </div>
      {props.note && <p className="text-xs text-muted-foreground">{props.note}</p>}
      {props.children}
    </div>
  );
}
