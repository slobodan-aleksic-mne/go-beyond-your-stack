import { Button } from "@/components/ui/button";
import { ApiError } from "@/api/client";

type ErrorStateProps = { error: Error; onRetry?: () => void };

/** 500s and failed reads: a generic message, Try again and Reload; details stay in the server logs. */
export function ErrorState({ error, onRetry }: ErrorStateProps) {
  const notFound = error instanceof ApiError && error.status === 404;
  return (
    <section role="alert" className="space-y-3 rounded-xl border bg-card p-6">
      <h2 className="text-lg font-semibold">
        {notFound ? "This isn't here yet" : "Something went wrong on our side"}
      </h2>
      <p className="max-w-prose text-sm text-muted-foreground">
        {notFound
          ? error.message
          : "Your data is saved. Try again in a moment; if it keeps happening, reload the page."}
      </p>
      <div className="flex gap-2">
        {onRetry && <Button onClick={onRetry}>Try again</Button>}
        <Button variant="outline" onClick={() => window.location.reload()}>
          Reload
        </Button>
      </div>
    </section>
  );
}
