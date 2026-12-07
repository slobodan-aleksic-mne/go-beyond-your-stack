import { GitBranch } from "lucide-react";
import { createContext, useCallback, useContext, useMemo, useState, type ReactNode } from "react";

import { PathChangeColumns } from "@/components/PathChangeColumns";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { PathChange } from "@/types";

type Ask = (preview: PathChange, onApprove: () => void) => void;
const ApprovalContext = createContext<Ask | null>(null);

/** Asks before a gap edit saves a new path version; null outside the Gap page (no asking). */
export const useApproval = () => useContext(ApprovalContext);

/** Wraps the Gap page: a gap add or remove on a built path opens this dialog with the API's
 * preview (what stays done, what changes, what comes next); only Approve saves the version. */
export function GapApprovalProvider({ children }: { children: ReactNode }) {
  const [pending, setPending] = useState<{ preview: PathChange; onApprove: () => void } | null>(
    null,
  );
  const ask = useCallback<Ask>((preview, onApprove) => setPending({ preview, onApprove }), []);
  const value = useMemo(() => ask, [ask]);
  const version = pending?.preview.version.split("→").pop()?.trim() ?? "";
  return (
    <ApprovalContext.Provider value={value}>
      {children}
      {pending && (
        <Dialog open onOpenChange={(open) => !open && setPending(null)}>
          <DialogContent className="sm:max-w-3xl">
            <DialogHeader>
              <DialogTitle className="flex items-center gap-2">
                <GitBranch aria-hidden className="size-4 text-brand" />
                {pending.preview.title}
                <span className="rounded-full bg-primary-soft px-2 py-0.5 font-mono text-[11px] font-medium text-brand">
                  {pending.preview.version}
                </span>
              </DialogTitle>
              <DialogDescription>{pending.preview.reason}</DialogDescription>
            </DialogHeader>
            <PathChangeColumns change={pending.preview} />
            <div className="flex flex-wrap justify-end gap-2 pt-2">
              <Button variant="outline" onClick={() => setPending(null)}>
                Cancel
              </Button>
              <Button
                onClick={() => {
                  pending.onApprove();
                  setPending(null);
                }}
              >
                Approve and save {version}
              </Button>
            </div>
          </DialogContent>
        </Dialog>
      )}
    </ApprovalContext.Provider>
  );
}
