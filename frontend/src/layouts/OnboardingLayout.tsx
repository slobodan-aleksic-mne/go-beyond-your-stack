import { Outlet } from "react-router";

import { BrandMark } from "@/components/BrandMark";
import { ThemeToggle } from "@/components/ThemeToggle";
import { SkipToDemoButton } from "@/features/onboarding/components/SkipToDemoButton";

/** First run: the brand, 'Skip to demo profile', and the wizard. No navigation yet. */
export function OnboardingLayout() {
  return (
    <>
      <header className="border-b bg-card">
        <div className="mx-auto flex h-14 max-w-2xl items-center justify-between px-4 sm:px-6">
          <span className="flex items-center gap-2">
            <BrandMark />
            <span className="text-sm font-semibold sm:hidden">Go beyond your stack</span>
          </span>
          <span className="flex items-center gap-1">
            <SkipToDemoButton variant="ghost" />
            <ThemeToggle />
          </span>
        </div>
      </header>
      <main className="mx-auto max-w-2xl px-4 py-8 sm:px-6">
        <Outlet />
      </main>
    </>
  );
}
