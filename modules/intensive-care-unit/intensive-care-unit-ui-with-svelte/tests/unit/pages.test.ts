import { afterEach, expect, test, vi } from "vitest";
import { handle } from "../../src/hooks.server.js";
import * as about from "../../src/routes/about/+page.server.js";
import * as bundle from "../../src/routes/bundle/+page.server.js";
import * as camIcu from "../../src/routes/cam-icu/+page.server.js";
import * as sofa from "../../src/routes/sofa/+page.server.js";

vi.mock("$app/env/private", () => ({ ICU_API_URL: "http://service" }));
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

// Each page: its path in the service, a form it takes, and one it does not.
const pages: [
  string,
  object,
  Record<string, string>,
  Record<string, string>,
  string,
][] = [
  [
    "/api/sofa",
    sofa,
    { glasgow_coma_scale: "15" },
    { glasgow_coma_scale: "x" },
    "glasgow_coma_scale",
  ],
  ["/api/cam-icu", camIcu, { rass: "0" }, { rass: "+5" }, "rass"],
  [
    "/api/bundle",
    bundle,
    { a_pain: "done" },
    { a_pain: "not_done" },
    "a_pain_reason",
  ],
];

test("a bad field stops each form, and nothing is sent or scored", async () => {
  for (const [path, page, , bad, field] of pages) {
    const fetchFn = answer(async () => Response.json({}));
    expect(await send(page, bad), path).toMatchObject({
      status: 400,
      data: { invalid: [field], result: null, unavailable: false },
    });
    expect(fetchFn).not.toHaveBeenCalled();
  }
});

test("an outage says so on each page and is never a result (H-011)", async () => {
  for (const [path, page, good] of pages)
    for (const [what, reply] of outages) {
      answer(reply);
      expect(await send(page, good), `${path}: ${what}`).toMatchObject({
        status: 502,
        data: { result: null, unavailable: true, values: good },
      });
    }
});

test("each page asks its own part of the service and passes the answer on", async () => {
  for (const [path, page, good] of pages) {
    const fetchFn = answer(async () => Response.json({ of: path }));
    expect(await send(page, good)).toMatchObject({
      result: { of: path },
      unavailable: false,
    });
    expect(fetchFn.mock.calls[0]![0]).toBe(`http://service${path}`);
  }
});

test("the about page tells an outage of one part from the other", async () => {
  vi.stubGlobal("fetch", async (url: string) =>
    url.endsWith("/api/site")
      ? new Response("", { status: 500 })
      : Response.json({ sofa: "s" }),
  );
  const load = about.load as unknown as () => Promise<unknown>;
  expect(await load()).toEqual({ tables: { sofa: "s" }, site: null });
});

test("no page is kept by a browser or a proxy", async () => {
  const response = await handle({
    event: {} as never,
    resolve: async () => new Response("page"),
  });
  expect(response.headers.get("cache-control")).toBe("no-store");
  expect(response.headers.get("x-content-type-options")).toBe("nosniff");
});
