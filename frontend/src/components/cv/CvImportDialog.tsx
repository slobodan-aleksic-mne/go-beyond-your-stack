import type { UseMutationResult } from "@tanstack/react-query";
import { useState } from "react";

import { ApiError } from "@/api/client";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { CvApply, CvImport, CvSourceFile } from "@/types";

import { CvDropzone } from "./CvDropzone";
import { CvReview } from "./CvReview";

type CvImportDialogProps = {
  /** The owning feature's parse mutation (POST /api/v1/cv-analyses). */
  parse: UseMutationResult<CvImport, Error, CvSourceFile>;
  applying: boolean;
  onApply: (apply: CvApply) => void;
  onClose: () => void;
  /** Where the ticked items go, e.g. "your profile" or "your setup". */
  target: string;
};

/** Upload a CV, then review what the AI found and tick what to keep. Nothing saves before Add. */
export function CvImportDialog({ parse, applying, onApply, onClose, target }: CvImportDialogProps) {
  const [source, setSource] = useState<CvSourceFile | null>(null);
  const reading = parse.isPending && source ? name(source) : null;
  const error =
    parse.error instanceof ApiError
      ? (parse.error.fields.file ?? parse.error.message)
      : parse.error
        ? "We couldn't read this file. Try again or choose another one."
        : undefined;
  const read = (s: CvSourceFile) => {
    setSource(s);
    parse.mutate(s);
  };
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{parse.data ? "Review what we found" : "Import your CV"}</DialogTitle>
          <DialogDescription>
            {parse.data
              ? `Untick anything wrong, set your levels, then add the rest to ${target}.`
              : "We suggest skills with levels and years, and the roles and projects they come from. You review everything first."}
          </DialogDescription>
        </DialogHeader>
        {parse.data ? (
          <CvReview
            key={parse.data.importId}
            data={parse.data}
            applying={applying}
            onApply={onApply}
            onBack={() => {
              parse.reset();
              setSource(null);
            }}
            onRetry={() => source && parse.mutate(source)}
          />
        ) : (
          <CvDropzone reading={reading} error={error} onPick={read} />
        )}
      </DialogContent>
    </Dialog>
  );
}

const name = (s: CvSourceFile) => (s.kind === "file" ? s.file.name : "the sample CV");
