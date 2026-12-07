import { toast } from "sonner";

import { CvImportDialog } from "@/components/cv/CvImportDialog";
import type { OnboardingDraft } from "@/types";

import { useApplyDraftCv, useParseDraftCv } from "../api";

type DraftCvImportProps = {
  draft: OnboardingDraft;
  onDraft: (draft: OnboardingDraft) => void;
  onClose: () => void;
};

/** The CV import in the wizard: ticked skills join the list; roles and projects save with you. */
export function DraftCvImport({ draft, onDraft, onClose }: DraftCvImportProps) {
  const parse = useParseDraftCv(draft);
  const apply = useApplyDraftCv();
  return (
    <CvImportDialog
      parse={parse}
      target="your setup"
      applying={apply.isPending}
      onClose={onClose}
      onApply={(a) =>
        apply.mutate(
          { draft, apply: a },
          {
            onSuccess: (next) => {
              onDraft(next);
              toast.success("Added from your CV. Check the levels, then continue.");
              onClose();
            },
            onError: (e) => toast.error(e.message),
          },
        )
      }
    />
  );
}
