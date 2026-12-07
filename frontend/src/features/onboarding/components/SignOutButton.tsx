import { LogOut } from "lucide-react";
import { useNavigate } from "react-router";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";

import { useSignOut } from "../api";

/** Header action: ends the demo session and returns to the welcome screen; the profile is kept. */
export function SignOutButton() {
  const signOut = useSignOut();
  const navigate = useNavigate();
  return (
    <Button
      variant="ghost"
      size="icon-sm"
      aria-label="Sign out"
      title="Sign out (your profile is kept)"
      className="rounded-full"
      disabled={signOut.isPending}
      onClick={() =>
        signOut.mutate(undefined, {
          onSuccess: () => {
            void navigate("/");
            toast.success("Signed out. Your profile is saved.");
          },
          onError: (e) => toast.error(e.message),
        })
      }
    >
      <LogOut aria-hidden />
    </Button>
  );
}
