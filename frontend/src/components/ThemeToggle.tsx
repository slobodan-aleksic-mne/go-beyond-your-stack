import { Monitor, Moon, Sun } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { setThemeChoice, themeChoice, type ThemeChoice } from "@/lib/theme";

const NEXT: Record<ThemeChoice, ThemeChoice> = { system: "light", light: "dark", dark: "system" };
const LABEL: Record<ThemeChoice, string> = {
  system: "Theme: system",
  light: "Theme: light",
  dark: "Theme: dark",
};
const ICON = { system: Monitor, light: Sun, dark: Moon };

/** Header button that cycles the theme: system → light → dark. */
export function ThemeToggle() {
  const [choice, setChoice] = useState<ThemeChoice>(themeChoice);
  const Icon = ICON[choice];
  const next = NEXT[choice];
  return (
    <Button
      size="icon-sm"
      variant="ghost"
      className="rounded-full"
      aria-label={`${LABEL[choice]}. Switch to ${next}`}
      title={`${LABEL[choice]} (click for ${next})`}
      onClick={() => {
        setThemeChoice(next);
        setChoice(next);
      }}
    >
      <Icon aria-hidden />
    </Button>
  );
}
