// Mock only, deleted with mock-api/. One mock endpoint: method, Express-style path under /api
// (written with its version, as in backend/ROUTES.md),
// and a handler that returns the JSON body (undefined → 204) or throws ApiError.
export type MockRequest = {
  params: Record<string, string>;
  query: Record<string, string | undefined>;
  body: unknown;
  /** Multipart routes only: the form's text fields and files (name and size). */
  form?: { fields: Record<string, string>; files: Record<string, { name: string; size: number }> };
};

export type Route = {
  method: "get" | "post" | "put" | "patch" | "delete";
  path: string;
  multipart?: boolean;
  /** 201 for a POST that stores a new resource; 200 otherwise (backend/DTOS.md). */
  status?: number;
  handler: (req: MockRequest) => unknown;
};

export const route = (
  method: Route["method"],
  path: string,
  handler: Route["handler"],
  multipart = false,
): Route => ({ method, path, handler, multipart });

/** A POST that stores a new resource: answered 201 Created. */
export const created = (path: string, handler: Route["handler"]): Route => ({
  ...route("post", path, handler),
  status: 201,
});
