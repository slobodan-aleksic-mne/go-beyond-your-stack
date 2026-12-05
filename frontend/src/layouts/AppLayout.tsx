import { NavLink, Outlet } from "react-router";

import { ProviderStrip } from "@/components/ProviderStrip";
import { useHealth } from "@/features/provider/api";
import { cn } from "@/lib/utils";

const navItems = [
  { to: "/profile", label: "Profile" },
  { to: "/gap", label: "Gap" },
  { to: "/path", label: "Path" },
  { to: "/history", label: "History" },
] as const;

export function AppLayout() {
  const health = useHealth();
  return (
    <div className="min-h-screen bg-background text-foreground">
      <header className="border-b">
        <div className="flex flex-wrap items-center gap-x-8 gap-y-2 px-4 py-3 sm:px-6">
          <span className="font-semibold whitespace-nowrap">Go Beyond Your Stack</span>
          <nav aria-label="Main" className="-mx-3 flex flex-wrap gap-1 sm:mx-0">
            {navItems.map((item) => (
              <NavLink
                key={item.to}
                to={item.to}
                className={({ isActive }) =>
                  cn(
                    "rounded-md px-3 py-1.5 text-sm font-medium text-muted-foreground hover:text-foreground",
                    isActive && "bg-muted text-foreground",
                  )
                }
              >
                {item.label}
              </NavLink>
            ))}
          </nav>
        </div>
        <ProviderStrip
          loading={health.isPending}
          provider={health.data?.provider}
          model={health.data?.model ?? undefined}
        />
      </header>
      <main className="mx-auto max-w-5xl px-4 py-8 sm:px-6">
        <Outlet />
      </main>
    </div>
  );
}
