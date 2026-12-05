import { Bot } from "lucide-react";

type ProviderStripProps = {
  loading?: boolean;
  provider?: string;
  model?: string;
};

/** Shows which LLM provider and model the API reports. Displays only what it is given. */
export function ProviderStrip({ loading, provider, model }: ProviderStripProps) {
  let text = "AI transfer coach unavailable. Fixed content is shown and labelled Fallback.";
  if (loading) text = "Checking the AI transfer coach…";
  else if (provider) text = `AI transfer coach: ${provider}${model ? `, ${model}` : ""}`;

  return (
    <p className="flex items-center gap-2 border-b bg-muted/40 px-4 py-1.5 text-xs text-muted-foreground sm:px-6">
      <Bot aria-hidden className="size-3.5" />
      {text}
    </p>
  );
}
