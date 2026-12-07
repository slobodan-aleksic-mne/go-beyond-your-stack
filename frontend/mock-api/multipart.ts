// Mock only. Just enough multipart/form-data parsing for the CV upload: text fields, and each
// file's name and size (the mock never reads file contents, as the API never stores the file).
import type { IncomingMessage } from "node:http";

import type { MockRequest } from "./route";

async function rawBody(req: IncomingMessage): Promise<Buffer> {
  const chunks: Buffer[] = [];
  for await (const chunk of req) chunks.push(chunk as Buffer);
  return Buffer.concat(chunks);
}

export async function readForm(req: IncomingMessage): Promise<NonNullable<MockRequest["form"]>> {
  const boundary = /boundary=(?:"([^"]+)"|([^;]+))/.exec(req.headers["content-type"] ?? "");
  const form: NonNullable<MockRequest["form"]> = { fields: {}, files: {} };
  const mark = boundary?.[1] ?? boundary?.[2];
  if (!mark) return form;
  const body = (await rawBody(req)).toString("latin1");
  for (const part of body.split(`--${mark}`)) {
    const split = part.indexOf("\r\n\r\n");
    if (split < 0) continue;
    const head = part.slice(0, split);
    const value = part.slice(split + 4).replace(/\r\n$/, "");
    const name = /name="([^"]*)"/.exec(head)?.[1];
    if (!name) continue;
    const filename = /filename="([^"]*)"/.exec(head)?.[1];
    if (filename === undefined) form.fields[name] = Buffer.from(value, "latin1").toString("utf8");
    else form.files[name] = { name: filename, size: Buffer.byteLength(value, "latin1") };
  }
  return form;
}
