/** Scrolls to the element with `id`: smoothly, or at once when the user asks for less motion. */
export function scrollToId(id: string) {
  const less = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  document.getElementById(id)?.scrollIntoView({ behavior: less ? "auto" : "smooth" });
}
