import { afterEach, expect, test, vi } from "vitest";
import { handle } from "../../src/hooks.server.js";
import * as knowledge from "../../src/routes/knowledge/+page.server.js";
import * as news2 from "../../src/routes/news2/+page.server.js";

vi.mock("$app/env/private", () => ({ CDS_API_URL: "http://service" }));
afterEach(() => vi.unstubAllGlobals());

const form = (fields: Record<string, string>) => {
  const data = new FormData();
  for (const [k, v] of Object.entries(fields)) data.set(k, v);
  return data;
};
const answer = (reply: () => Promise<Response>) => {
  const fetchFn = vi.fn<typeof fetch>(reply);
  vi.stubGlobal("fetch", fetchFn);
  return fetchFn;
};
/** Post a form to a page's action. */
const send = (
  page: object,
  fields: Record<string, string>,
): Promise<unknown> => {
  const { actions } = page as {
    actions: { default: (event: unknown) => Promise<unknown> };
  };
  return actions.default({
    request: new Request("http://ui/", { method: "POST", body: form(fields) }),
  });
};

const outages: [string, () => Promise<Response>][] = [
  ["no answer", async () => Promise.reject(new TypeError("refused"))],
  ["an error", async () => new Response("{}", { status: 500 })],
];

test("a bad field stops the form, and nothing is sent or scored", async () => {
  const fetchFn = answer(async () => Response.json({}));
  const said = await send(news2, { pulse: "7o" });
  expect(said).toMatchObject({
    status: 400,
    data: { invalid: ["pulse"], result: null, unavailable: false },
  });
  expect(fetchFn).not.toHaveBeenCalled();
});

test("an outage says so, keeps what was typed, and gives no score", async () => {
  for (const [what, reply] of outages) {
    answer(reply);
    expect(await send(news2, { pulse: "70" }), what).toMatchObject({
      status: 502,
      data: { result: null, unavailable: true, values: { pulse: "70" } },
    });
  }
});

test("the service's score is passed on as it is", async () => {
  const fetchFn = answer(async () => Response.json({ total: null }));
  expect(await send(news2, { pulse: "70" })).toMatchObject({
    result: { total: null },
    unavailable: false,
  });
  expect(fetchFn.mock.calls[0]![0]).toBe("http://service/api/news2");
});

test("the sources page tells an outage of one part from the other", async () => {
  answer(async () => Response.json([]));
  const load = knowledge.load as unknown as () => Promise<unknown>;
  expect(await load()).toEqual({ knowledge: [], site: [] });
  vi.stubGlobal("fetch", async (url: string) =>
    url.endsWith("/api/site")
      ? new Response("", { status: 500 })
      : Response.json([]),
  );
  expect(await load()).toEqual({ knowledge: [], site: null });
});

test("no page is kept by a browser or a proxy", async () => {
  const response = await handle({
    event: {} as never,
    resolve: async () => new Response("page"),
  });
  expect(response.headers.get("cache-control")).toBe("no-store");
  expect(response.headers.get("x-content-type-options")).toBe("nosniff");
});

test("a score whose limits cannot be read says so", async () => {
  vi.stubGlobal("fetch", async (url: string) =>
    url.endsWith("/api/news2")
      ? Response.json({ total: 2 })
      : new Response("", { status: 500 }),
  );
  expect(await send(news2, { pulse: "70" })).toMatchObject({
    result: { total: 2 },
    source: null,
  });
});

test("a score comes with the limits and source of NEWS2, not another's", async () => {
  const source = { limits: "adults only", citation: "C", url: "u" };
  vi.stubGlobal("fetch", async (url: string) =>
    url.endsWith("/api/news2")
      ? Response.json({ total: 2 })
      : Response.json([
          { id: "other", source: { limits: "no" } },
          { id: "news2", source },
        ]),
  );
  expect(await send(news2, { pulse: "70" })).toMatchObject({ source });
});
