// The proxy relays the version a read carries and the one a save names, so
// that the service can refuse a save made from an older version.

import { describe, it, expect } from "vitest";
import { GET, PUT } from "../../src/routes/api/proxy/[...path]/+server";

type Handler = (event: unknown) => Promise<Response>;

async function call(handler: unknown, request: Request) {
  const seen: Headers[] = [];
  const response = await (handler as Handler)({
    request,
    params: { path: "api/care-pathways/p1" },
    url: new URL(request.url),
    locals: {},
    cookies: { get: () => "token" },
    fetch: async (_url: unknown, init: RequestInit = {}) => {
      seen.push(new Headers(init.headers));
      return Response.json({}, { headers: { etag: 'W/"43"' } });
    },
  });
  return { response, sent: seen[0] };
}

describe("the care pathway proxy", () => {
  const url = "http://ui.test/api/proxy/api/care-pathways/p1";

  it("relays the ETag of a read", async () => {
    const { response } = await call(GET, new Request(url));
    expect(response.headers.get("etag")).toBe('W/"43"');
  });

  it("sends If-Match on to the service", async () => {
    const request = new Request(url, {
      method: "PUT",
      headers: { "x-csrf-token": "token", "if-match": 'W/"42"' },
      body: "{}",
    });
    const { sent } = await call(PUT, request);
    expect(sent?.get("if-match")).toBe('W/"42"');
  });
});
