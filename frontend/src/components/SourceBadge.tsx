import { Bot, FileText, LifeBuoy } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import type { ContentSource } from "@/types";

const meta: Record<ContentSource, { label: string; title: string; Icon: typeof Bot }> = {
  ai: { label: "AI", title: "Written by the AI transfer coach", Icon: Bot },
  fallback: {
    label: "Fallback",
    title: "The AI was unavailable; fixed content is shown",
    Icon: LifeBuoy,
  },
  template: {
    label: "Template",
    title: "Standard content, not personalised by the AI",
    Icon: FileText,
  },
};

/** Shows who produced a result, from the API's `source` field. */
export function SourceBadge({ source }: { source: ContentSource }) {
  const { label, title, Icon } = meta[source];
  return (
    <Badge variant={source === "ai" ? "default" : "outline"} title={title}>
      <Icon aria-hidden />
      {label}
    </Badge>
  );
}
