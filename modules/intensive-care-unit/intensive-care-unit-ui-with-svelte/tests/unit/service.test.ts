import { expect, test, vi } from "vitest";
import { call } from "../../src/lib/service.js";

test("a refusal, a broken answer and an outage are all null, never an empty result", async () => {
  const answers = [
    async () => new Response("{}", { status: 500 }),
    async () => new Response("not json"),
    async () => Promise.reject(new TypeError("refused")),
  ];
  for (const answer of answers)
    expect(await call("http://x", "/y", undefined, answer)).toBeNull();
});

test("it posts JSON with the version header", async () => {
  const fetchFn = vi.fn<typeof fetch>(async () => Response.json({ ok: true }));
  expect(await call("http://x/", "/y", { a: 1 }, fetchFn)).toEqual({
    ok: true,
  });
  const [url, init] = fetchFn.mock.calls[0]!;
  expect(url).toBe("http://x/y");
  expect(init).toMatchObject({
    method: "POST",
    body: '{"a":1}',
    headers: { "accepts-version": "1" },
  });
});
