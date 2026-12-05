import { Badge } from "@/components/ui/badge";

type ProviderStripProps = {
  provider?: string;
  model?: string;
};

/** Shows which LLM provider and model the API reports. Displays only what it is given. */
export function ProviderStrip({ provider, model }: ProviderStripProps) {
  return (
    <div className="flex items-center gap-2 border-b bg-muted/40 px-6 py-1.5 text-xs text-muted-foreground">
      <span>Transfer coach</span>
      {provider ? (
        <Badge variant="secondary">{model ? `${provider} · ${model}` : provider}</Badge>
      ) : (
        <Badge variant="outline">provider not connected</Badge>
      )}
    </div>
  );
}
