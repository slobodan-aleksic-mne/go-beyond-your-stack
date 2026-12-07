// Dev only, removed with mock-api/. Sends the page's demo switches (?llm=failing, ?conflict=once,
// ?fail=once, ?missed=2) to the mock API once per page load, before the first request.
const NAMES = ["llm", "conflict", "fail", "missed"];

export async function sendDemoSwitches(): Promise<void> {
  if (!import.meta.env.DEV) return;
  const params = new URLSearchParams(window.location.search);
  const picked = Object.fromEntries(
    NAMES.flatMap((n) => (params.has(n) ? [[n, params.get(n)]] : [])),
  );
  if (Object.keys(picked).length === 0) return;
  await fetch("/api/demo/switches", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(picked),
  }).catch(() => undefined);
}
