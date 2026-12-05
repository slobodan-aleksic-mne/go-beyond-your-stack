import { NavLink, Outlet } from "react-router";

import { ProviderStrip } from "@/components/ProviderStrip";
import { cn } from "@/lib/utils";

const navItems = [
  { to: "/profile", label: "Profile" },
  { to: "/gap", label: "Gap" },
  { to: "/path", label: "Path" },
  { to: "/history", label: "History" },
] as const;

export function AppLayout() {
  return (
    <div className="min-h-screen bg-background text-foreground">
      <header className="border-b">
        <div className="flex items-center gap-8 px-6 py-3">
          <span className="font-semibold">Go Beyond Your Stack</span>
          <nav aria-label="Main" className="flex gap-1">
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
        <ProviderStrip />
      </header>
      <main className="mx-auto max-w-5xl px-6 py-8">
        <Outlet />
      </main>
    </div>
  );
}
