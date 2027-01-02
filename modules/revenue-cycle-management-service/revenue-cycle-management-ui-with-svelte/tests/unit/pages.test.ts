import { afterEach, expect, test, vi } from "vitest";
import { handle } from "../../src/hooks.server.ts";
import * as claim from "../../src/routes/+page.server.ts";
import * as measures from "../../src/routes/measures/+page.server.ts";
import * as plans from "../../src/routes/payment-plans/+page.server.ts";

vi.mock("$app/env/private", () => ({ RCM_API_URL: "http://service" }));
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

const DOWN = "The billing service did not answer. Nothing was worked out.";
const FAILED = "The billing service could not do this. Nothing was worked out.";

const claimForm = {
  claim: "c1",
  patient: "p1",
  currency: "GBP",
  on: "2026-03-10",
  insurer: "i1",
  date_1: "2026-03-02",
  system_1: "other",
  code_1: "visit",
  quantity_1: "1",
  amount_1: "10",
};
const planForm = {
  currency: "GBP",
  balance: "10",
  count: "2",
  first_due: "2026-04-01",
};
const measuresForm = {
  currency: "GBP",
  accepted_first_time: "1",
  sent: "2",
  owed: "10",
  charged: "20",
  period_days: "30",
};

// Each page: its path in the service, a form it takes, and where its answer goes.
const pages: [string, object, Record<string, string>, string][] = [
  ["/api/claims/check", claim, claimForm, "claim"],
  ["/api/payment-plans", plans, planForm, "plan"],
  ["/api/measures", measures, measuresForm, "measures"],
];

test("a form with a bad field is given back, and nothing is sent", async () => {
  for (const [path, page, good] of pages) {
    const fetchFn = answer(async () => Response.json({}));
    const bad = { ...good, currency: "XXX" };
    expect(await send(page, bad), path).toMatchObject({
      status: 400,
      data: { form: bad, errors: { currency: "Choose a currency" } },
    });
    expect(fetchFn).not.toHaveBeenCalled();
  }
});

test("an outage, an error and a broken answer each say that nothing was worked out", async () => {
  for (const [path, page, good] of pages)
    for (const [said, reply] of [
      [DOWN, async () => Promise.reject(new TypeError("refused"))],
      [DOWN, async () => new Response("not json")],
      [FAILED, async () => Response.json({}, { status: 500 })],
      // A refusal that does not explain itself is not quoted.
      [FAILED, async () => Response.json({ detail: 7 }, { status: 422 })],
    ] as [string, () => Promise<Response>][]) {
      answer(reply);
      expect(await send(page, good), path).toMatchObject({
        status: 422,
        data: { form: good, refusal: said },
      });
    }
});

test("the service's own refusal is passed on in its words", async () => {
  answer(async () =>
    Response.json({ detail: "count must be 1 or more" }, { status: 422 }),
  );
  expect(await send(plans, planForm)).toMatchObject({
    data: {
      refusal: "The billing service refused this: count must be 1 or more.",
    },
  });
});

test("each page asks its own part of the service and passes the answer on", async () => {
  for (const [path, page, good, name] of pages) {
    const fetchFn = answer(async () => Response.json({ of: path }));
    expect(await send(page, good)).toEqual({
      form: good,
      [name]: { of: path },
    });
    expect(fetchFn.mock.calls[0]![0]).toBe(`http://service${path}`);
  }
});

test("a date field starts at today where the server is, not in UTC", () => {
  const zone = process.env.TZ;
  process.env.TZ = "Europe/London";
  // Half past midnight in summer time: still the day before in UTC.
  vi.useFakeTimers({ now: new Date("2026-06-30T23:30:00Z") });
  try {
    for (const page of [claim, plans]) {
      const load = page.load as unknown as () => { today: string };
      expect(load().today).toBe("2026-07-01");
    }
  } finally {
    vi.useRealTimers();
    if (zone === undefined) delete process.env.TZ;
    else process.env.TZ = zone;
  }
});

test("a page is not kept by a browser or a proxy, and a file may be", async () => {
  const through = (type: string) =>
    handle({
      event: {} as never,
      resolve: async () =>
        new Response("x", { headers: { "content-type": type } }),
    });
  const page = await through("text/html; charset=utf-8");
  expect(page.headers.get("cache-control")).toBe("no-store");
  expect(page.headers.get("x-frame-options")).toBe("DENY");
  expect((await through("text/css")).headers.get("cache-control")).toBeNull();
});

test("a refusal that points at a field says which line and which part", async () => {
  for (const [pointer, where] of [
    ["#/claim/lines/0/code", "line 1, code"],
    ["#/claim/lines/0/diagnoses/0/code", "line 1, diagnoses"],
    ["#/coverage/valid_from", "coverage, valid from"],
  ]) {
    answer(async () =>
      Response.json(
        { detail: "does not fit", errors: [{ pointer }] },
        { status: 422 },
      ),
    );
    expect(await send(claim, claimForm)).toMatchObject({
      data: {
        refusal: `The billing service refused this: does not fit (${where}).`,
      },
    });
  }
});
