/** An HTTP error from the API, carrying the status and the API's message. */
export class ApiError extends Error {
  readonly status: number;
  /** 422 only: one message per invalid field, shown next to it. */
  readonly fields: Partial<Record<string, string>>;
  /** A stable value: not_found, invalid, conflict, ai_unavailable, bad_request, internal. */
  readonly code: string;

  constructor(
    status: number,
    message: string,
    fields: Partial<Record<string, string>> = {},
    code = "",
  ) {
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.fields = fields;
    this.code = code;
  }
}

/** Every 4xx and 5xx body (backend/DTOS.md). */
type ErrorBody = { error?: string; code?: string; fields?: Partial<Record<string, string>> };

/** The one fetch helper: JSON in, JSON out, non-2xx responses become ApiError. */
export async function request<T>(url: string, init?: RequestInit): Promise<T> {
  // FormData (the CV upload) sets its own multipart content type.
  const json = !(init?.body instanceof FormData);
  const res = await fetch(url, {
    ...init,
    headers: { ...(json && { "Content-Type": "application/json" }), ...init?.headers },
  });

  if (!res.ok) {
    const body = (await res.json().catch(() => ({}))) as ErrorBody;
    throw new ApiError(res.status, body.error ?? res.statusText, body.fields, body.code);
  }

  if (res.status === 204) {
    return undefined as T;
  }
  return (await res.json()) as T;
}

/** The versioned API root; every route but /api/health is under it (backend/ROUTES.md). */
export const API = "/api/v1";

/** /api/v1/users/{user_id}… for the user's own resources. */
export const userUrl = (userId: string, path = "") =>
  `${API}/users/${encodeURIComponent(userId)}${path}`;

/** One path segment, encoded. */
export const seg = (id: string) => `/${encodeURIComponent(id)}`;

/** A write with an optional JSON body. */
export const send = (method: "POST" | "PUT" | "PATCH" | "DELETE", body?: unknown): RequestInit => ({
  method,
  body: body === undefined ? undefined : JSON.stringify(body),
});

/** A query string from the defined values, e.g. "?q=elixir&exclude=a,b". */
export function query(params: Record<string, string | undefined>): string {
  const q = new URLSearchParams();
  for (const [k, v] of Object.entries(params)) if (v !== undefined) q.set(k, v);
  const text = q.toString();
  return text ? `?${text}` : "";
}

/** A write the API answers with 204 No Content. */
export const command = (url: string, init: RequestInit): Promise<void> =>
  request<undefined>(url, init).then(() => undefined);
