import type { CvSourceFile } from "@/types";

/** The CV as multipart: the file, or a flag for the built-in sample. */
export function cvForm(src: CvSourceFile, extra: Record<string, string> = {}): FormData {
  const form = new FormData();
  if (src.kind === "file") form.set("file", src.file);
  else form.set("sample", "true");
  for (const [k, v] of Object.entries(extra)) form.set(k, v);
  return form;
}
