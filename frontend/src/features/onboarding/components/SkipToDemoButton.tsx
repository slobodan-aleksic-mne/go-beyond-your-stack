import { useNavigate } from "react-router";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";

import { useLoadDemo } from "../api";

/** The demo backup: loads Ana's profile and path, then opens the Profile (the demo starts
 * there, not on Progress). */
export function SkipToDemoButton({ variant = "link" }: { variant?: "link" | "ghost" }) {
  const demo = useLoadDemo();
  const navigate = useNavigate();
  return (
    <Button
      variant={variant}
      size="sm"
      disabled={demo.isPending}
      onClick={() =>
        demo.mutate(undefined, {
          onSuccess: () => void navigate("/profile"),
          onError: (e) => toast.error(e.message),
        })
      }
    >
      Skip to demo profile
    </Button>
  );
}
