// Light and dark are both first-class. The user picks one, or follows the system setting
// (the default). The choice is kept in localStorage. Presentation only.

export type ThemeChoice = "system" | "light" | "dark";

const KEY = "theme";
const query = window.matchMedia("(prefers-color-scheme: dark)");

export function themeChoice(): ThemeChoice {
  const saved = localStorage.getItem(KEY);
  return saved === "light" || saved === "dark" ? saved : "system";
}

function apply(): void {
  const choice = themeChoice();
  const dark = choice === "dark" || (choice === "system" && query.matches);
  document.documentElement.classList.toggle("dark", dark);
}

export function setThemeChoice(choice: ThemeChoice): void {
  if (choice === "system") localStorage.removeItem(KEY);
  else localStorage.setItem(KEY, choice);
  apply();
}

/** Applies the saved choice now and follows system changes while the choice is "system". */
export function followSystemTheme(): void {
  apply();
  query.addEventListener("change", apply);
}
