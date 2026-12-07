import { toast } from "sonner";

import { CvImportDialog } from "@/components/cv/CvImportDialog";

import { useApplyCv, useParseCv } from "../api";

/** The CV import on Profile: ticked skills, roles and projects go to the profile in one write. */
export function ProfileCvImport({ userId, onClose }: { userId: string; onClose: () => void }) {
  const parse = useParseCv();
  const apply = useApplyCv(userId);
  return (
    <CvImportDialog
      parse={parse}
      target="your profile"
      applying={apply.isPending}
      onClose={onClose}
      onApply={(a) =>
        apply.mutate(a, {
          onSuccess: () => {
            toast.success("Added from your CV");
            onClose();
          },
          onError: (e) => toast.error(e.message),
        })
      }
    />
  );
}
