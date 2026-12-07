import { FileText, LoaderCircle, ShieldCheck, Upload } from "lucide-react";
import { useRef, useState } from "react";

import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";
import type { CvSourceFile } from "@/types";

type CvDropzoneProps = {
  /** The file being read, while the API parses it. */
  reading: string | null;
  error?: string;
  onPick: (source: CvSourceFile) => void;
};

/** Drop or choose a CV (PDF, DOCX, TXT), or try the sample; the API checks type and size. */
export function CvDropzone({ reading, error, onPick }: CvDropzoneProps) {
  const input = useRef<HTMLInputElement>(null);
  const [over, setOver] = useState(false);
  if (reading)
    return (
      <div
        role="status"
        className="flex flex-col items-center gap-3 rounded-xl border bg-surface-low px-6 py-10 text-center"
      >
        <LoaderCircle aria-hidden className="size-6 animate-spin text-brand" />
        <p className="text-sm font-medium">Reading {reading}…</p>
        <p className="max-w-xs text-xs text-muted-foreground">
          The AI looks for skills, roles and projects and matches each one to the skill graph.
        </p>
      </div>
    );
  const pick = (file: File | undefined) => file && onPick({ kind: "file", file });
  return (
    <div className="space-y-3">
      <div
        onDragOver={(e) => {
          e.preventDefault();
          setOver(true);
        }}
        onDragLeave={() => setOver(false)}
        onDrop={(e) => {
          e.preventDefault();
          setOver(false);
          pick(e.dataTransfer.files[0]);
        }}
        className={cn(
          "flex flex-col items-center gap-3 rounded-xl border-2 border-dashed px-6 py-8 text-center transition-colors",
          over ? "border-primary bg-primary-soft" : "bg-surface-low",
          error && "border-danger/60",
        )}
      >
        <span className="grid size-11 place-items-center rounded-full bg-card shadow-sm">
          <Upload aria-hidden className="size-5 text-brand" />
        </span>
        <div className="space-y-1">
          <p className="text-sm font-medium">Drop your CV here</p>
          <p className="text-xs text-muted-foreground">PDF, Word (.docx) or text · up to 5 MB</p>
        </div>
        <input
          ref={input}
          type="file"
          accept=".pdf,.docx,.txt,application/pdf,text/plain,application/vnd.openxmlformats-officedocument.wordprocessingml.document"
          className="sr-only"
          aria-label="Choose your CV file"
          onChange={(e) => {
            pick(e.target.files?.[0]);
            e.target.value = "";
          }}
        />
        <Button size="sm" onClick={() => input.current?.click()}>
          Choose file
        </Button>
        {error && (
          <p role="alert" className="text-xs text-danger">
            {error}
          </p>
        )}
      </div>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="flex items-start gap-1.5 text-xs text-muted-foreground">
          <ShieldCheck aria-hidden className="mt-px size-3.5 shrink-0 text-success" />
          Read once and never stored. Only what you tick is saved.
        </p>
        <Button size="sm" variant="ghost" onClick={() => onPick({ kind: "sample" })}>
          <FileText aria-hidden /> Try the sample CV
        </Button>
      </div>
    </div>
  );
}
