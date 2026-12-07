import type { ComponentProps } from "react";

import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

type FormFieldProps = { id: string; label: string; error?: string } & ComponentProps<typeof Input>;

/** A labelled input with the API's 422 message for it underneath. */
export function FormField({ id, label, error, ...input }: FormFieldProps) {
  return (
    <div className="space-y-1.5">
      <Label htmlFor={id}>{label}</Label>
      <Input id={id} aria-invalid={!!error} {...input} />
      {error && <p className="text-xs text-danger">{error}</p>}
    </div>
  );
}
