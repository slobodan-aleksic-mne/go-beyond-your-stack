import { BookOpen, ExternalLink, FileText, Video } from "lucide-react";

import type { Resource } from "@/types";

const icons = { docs: FileText, guide: BookOpen, video: Video } as const;

/** Curated links from resources.json, opened in a new tab; never embedded. */
export function ResourceLinks({ resources }: { resources: Resource[] }) {
  if (!resources.length) return null;
  return (
    <div className="space-y-2">
      <p className="text-sm font-medium">Resources</p>
      <ul className="grid gap-2 sm:grid-cols-3">
        {resources.map((r) => {
          const Icon = icons[r.kind];
          return (
            <li key={r.url}>
              <a
                href={r.url}
                target="_blank"
                rel="noreferrer noopener"
                className="flex h-full flex-col gap-1 rounded-lg border p-3 hover:bg-surface-low focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
              >
                <span className="flex items-center gap-1.5 text-[11px] text-muted-foreground">
                  <Icon aria-hidden className="size-3.5" /> {r.meta}
                  <ExternalLink aria-hidden className="ml-auto size-3" />
                </span>
                <span className="text-sm font-medium">{r.title}</span>
                <span className="sr-only">(opens in a new tab)</span>
              </a>
            </li>
          );
        })}
      </ul>
    </div>
  );
}
