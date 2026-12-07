import { Home } from "lucide-react";
import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import type { HomeStackOffer } from "@/types";

import { useSetHomeStack } from "../api";

/** After the last step, for a user with no home stack: make the finished stack their home. */
export function HomeStackOfferCard({ offer }: { offer: HomeStackOffer }) {
  const [hidden, setHidden] = useState(false);
  const set = useSetHomeStack();
  if (hidden) return null;
  return (
    <section
      aria-labelledby="home-offer-title"
      className="flex flex-wrap items-start gap-3 rounded-xl border border-primary/40 bg-primary-soft/40 p-4"
    >
      <Home aria-hidden className="mt-0.5 size-5 shrink-0 text-primary" />
      <div className="min-w-0 flex-1 space-y-1">
        <h2 id="home-offer-title" className="text-sm font-medium">
          {offer.title}
        </h2>
        <p className="text-xs text-muted-foreground">{offer.text}</p>
        <div className="flex flex-wrap gap-2 pt-1.5">
          <Button
            size="sm"
            disabled={set.isPending}
            onClick={() =>
              set.mutate(offer.stack, {
                onSuccess: () => toast.success(`${offer.stack} is now your home stack`),
                onError: (e) => toast.error(e.message),
              })
            }
          >
            {offer.action}
          </Button>
          <Button size="sm" variant="outline" onClick={() => setHidden(true)}>
            Not now
          </Button>
        </div>
      </div>
    </section>
  );
}
