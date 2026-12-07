// Mock only. Where the demo state lives: json-server's database (mock-api/db.json), one saved
// profile per user plus who is signed in. server.ts binds it at start; the endpoints read and
// write the signed-in user's state through scenario.ts only.
type Db = { read: () => unknown; write: (value: unknown) => void };
type Root = { current: string | null; users: Record<string, unknown> };

let db: Db | null = null;

export function bindStore(next: Db): void {
  db = next;
}

function root(): Root {
  const raw = (db?.read() ?? {}) as Partial<Root> & Record<string, unknown>;
  // A db.json from before multi-user held one profile; it becomes the demo user's.
  if (!raw.users && raw.user) {
    const { signedOut, ...profile } = raw;
    return { current: signedOut === true ? null : "ana", users: { ana: profile } };
  }
  return { current: raw.current ?? null, users: raw.users ?? {} };
}

let paused = false;
const save = (r: Root) => (paused ? undefined : db?.write(r));

/** Runs fn with saving paused: a dry run for previews (scenario.ts restores its own cache). */
export function withoutSaving<T>(fn: () => T): T {
  paused = true;
  try {
    return fn();
  } finally {
    paused = false;
  }
}

/** The signed-in user's id, or null. */
export const currentUserId = (): string | null => root().current;

export function setCurrentUser(id: string | null): void {
  save({ ...root(), current: id });
}

/** Every saved profile, for "sign in as …". */
export const savedUsers = (): [string, unknown][] => Object.entries(root().users);

export const readState = (): unknown => {
  const r = root();
  return r.current ? (r.users[r.current] ?? null) : null;
};

export function writeState(value: unknown): void {
  const r = root();
  if (r.current) save({ ...r, users: { ...r.users, [r.current]: value } });
}
