import { readFileSync } from "node:fs";
import { page } from "$app/state";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import PatientPage from "../../src/routes/patients/[id]/+page.svelte";
import { STRINGS } from "../../src/lib/strings";

// CQ-35. The whole page for one patient, with only the network and the address replaced. The lists on it are not
// answered here (404): each has its own tests.
vi.mock("$app/state", async () => {
  const { SvelteURL } = await import("svelte/reactivity");
  const url = new SvelteURL("http://x/en-001/patients/p1");
  return {
    page: {
      get params() {
        return { id: url.pathname.split("/").at(-1) };
      },
      data: { locale: "en-001" },
      url,
    },
  };
});

const PATIENT = {
  id: "p1",
  version: 4,
  author: "dr-a",
  site_time_zone: "UTC",
  site_time_zone_set: true,
  photo_version: null,
  photo_record_version: 2,
  replaces: [],
  merges: [],
  patient: {
    names: [{ family: "Rivers", given: ["Morgan"] }],
    birth_date: "1980-02-14",
    identifiers: [],
    addresses: [],
    telecom: [],
  },
};

let answer: { status: number; body: unknown };
let allergies: { status: number; body: unknown };
let asked: string[];
let saves: Record<string, unknown>[];
let saveStatus: number;
let grant: Promise<Response> | undefined;
beforeEach(() => {
  page.url.pathname = "/en-001/patients/p1";
  grant = undefined;
  answer = { status: 200, body: PATIENT };
  allergies = { status: 404, body: {} };
  asked = [];
  saves = [];
  saveStatus = 409;
  // jsdom says that the page is hidden, and a hidden page does not look again.
  vi.spyOn(document, "hidden", "get").mockReturnValue(false);
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string, init: RequestInit) => {
      const reply = (status: number, body: unknown) =>
        new Response(JSON.stringify(body), { status });
      asked.push(url);
      if (url.endsWith("/p1/break-glass") && grant) return grant;
      if (url.endsWith("/patients/p2"))
        return reply(200, {
          ...PATIENT,
          id: "p2",
          patient: {
            ...PATIENT.patient,
            names: [{ family: "Hills", given: ["Sam"] }],
          },
        });
      if (url.endsWith("/p1/allergies"))
        return reply(allergies.status, allergies.body);
      if (url !== "/api/proxy/api/patients/p1") return reply(404, {});
      if (init.method === "PUT") {
        saves.push(JSON.parse(init.body as string) as Record<string, unknown>);
        return reply(saveStatus, {});
      }
      return reply(answer.status, answer.body);
    }),
  );
});
afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

const heading = (name: string) => screen.queryByRole("heading", { name });
const banner = () => screen.queryByRole("heading", { name: /RIVERS/ });
const alerts = () =>
  screen.queryAllByRole("alert").map((a) => a.textContent.trim());
const shown = () => waitFor(() => expect(banner()).not.toBeNull());

describe("the patient page (CQ-35)", () => {
  it("matches both stages of the chart load scenario (AD-81)", async () => {
    const expected = JSON.parse(
      readFileSync("../scripts/load/chart-open.json", "utf8"),
    ) as { initial: string[]; afterIdentity: string[] };
    const identity = Promise.withResolvers<Response>();
    const fallback = fetch;
    const patient = "/api/proxy/api/patients/p1";
    vi.stubGlobal("fetch", (url: string, init: RequestInit) => {
      if (url !== patient) return fallback(url, init);
      asked.push(url);
      return identity.promise;
    });
    render(PatientPage);
    await waitFor(() => expect(asked).toContain(patient));
    const paths = () => asked.map((url) => url.replace(patient, "")).sort();
    expect(paths()).toEqual(["", ...expected.initial].sort());
    asked.length = 0;
    identity.resolve(Response.json(PATIENT));
    await shown();
    expect(paths()).toEqual(expected.afterIdentity.sort());
  });

  it("shows who it is, and the forms to change the record", async () => {
    render(PatientPage);
    await shown();
    expect(heading(STRINGS.photoTitle)).not.toBeNull();
    expect(heading(STRINGS.mergeTitle)).not.toBeNull();
    expect(screen.getByRole("button", { name: STRINGS.save })).toBeDefined();
  });

  it("says why there is no record to show, in words that fit, and offers no form", async () => {
    for (const [status, body, words] of [
      [401, {}, STRINGS.signInRequired],
      [403, {}, STRINGS.forbidden],
      [404, {}, STRINGS.notFound],
      [500, {}, STRINGS.error],
      // Answered as found, with no patient in it (CQ-32).
      [200, { id: "p1" }, STRINGS.error],
    ] as const) {
      answer = { status, body };
      const { unmount } = render(PatientPage);
      await waitFor(() => expect(alerts(), String(status)).toEqual([words]));
      expect(banner()).toBeNull();
      expect(heading(STRINGS.photoTitle)).toBeNull();
      expect(screen.queryByRole("button", { name: STRINGS.save })).toBeNull();
      unmount();
    }
  });

  it("a record merged away says so, links to the one that survives, and takes no change", async () => {
    answer = { status: 200, body: { ...PATIENT, replaced_by: "p9" } };
    render(PatientPage);
    await shown();
    expect(screen.getByText(STRINGS.mergedNotice)).toBeDefined();
    expect(
      screen
        .getByRole("link", { name: STRINGS.mergedOpen })
        .getAttribute("href"),
    ).toMatch(/\/patients\/p9$/);
    expect(heading(STRINGS.photoTitle)).toBeNull();
    expect(heading(STRINGS.mergeTitle)).toBeNull();
    expect(screen.queryByRole("button", { name: STRINGS.save })).toBeNull();
  });

  it("a save names the version that was read, and one refused as out of date keeps the typing", async () => {
    render(PatientPage);
    await shown();
    const postcode = screen.getByLabelText(
      STRINGS.postalCode,
    ) as HTMLInputElement;
    await fireEvent.input(postcode, { target: { value: "AB1 2CD" } });
    await fireEvent.click(screen.getByRole("button", { name: STRINGS.save }));
    await waitFor(() => expect(saves).toHaveLength(1));
    expect(saves[0]!.expected_version).toBe(4);
    await waitFor(() =>
      expect(alerts().join(" ")).toContain(STRINGS.conflictChanged),
    );
    expect(postcode.value).toBe("AB1 2CD");
  });

  it("clears the record at once when a later look is refused (CQ-54)", async () => {
    render(PatientPage);
    await shown();
    answer = { status: 403, body: {} };
    document.dispatchEvent(new Event("visibilitychange"));
    await waitFor(() => expect(banner()).toBeNull());
    expect(alerts()).toEqual([STRINGS.forbidden]);
    expect(screen.queryByRole("link", { name: STRINGS.auTitle })).toBeNull();
    expect(heading(STRINGS.photoTitle)).toBeNull();
    expect(screen.queryByRole("button", { name: STRINGS.save })).toBeNull();
  });

  it("reads every section again when a look is refused what it was given, whoever opened the access (ERV-3)", async () => {
    // Emergency access was opened before this page was loaded: nothing here knows when it ends.
    allergies = {
      status: 200,
      body: { allergies: [], summary: { state: "not-recorded" } },
    };
    render(PatientPage);
    await shown();
    const read = (list: string) =>
      asked.filter((url) => url.endsWith(`/p1/${list}`)).length;
    await waitFor(() => expect(read("problems")).toBe(1));
    await waitFor(() =>
      expect(document.body.textContent).toContain(
        STRINGS.bannerAllergiesUnknown,
      ),
    );
    allergies = { status: 403, body: { break_glass_offer: true } };
    document.dispatchEvent(new Event("visibilitychange"));
    await waitFor(() => expect(read("problems")).toBe(2));
    expect(read("referrals")).toBe(2);
    // Refused again is no news.
    document.dispatchEvent(new Event("visibilitychange"));
    await waitFor(() => expect(read("allergies")).toBe(3));
    expect(read("problems")).toBe(2);
  });

  it("keeps a new fluid entry when allergy access closes (AD-92)", async () => {
    allergies = {
      status: 200,
      body: { allergies: [], summary: { state: "not-recorded" } },
    };
    const fallback = fetch;
    const pending = Promise.withResolvers<Response>();
    const list = { entries: [], completeness: "whole" };
    let reads = 0;
    vi.stubGlobal(
      "fetch",
      vi.fn((url: string, init: RequestInit) => {
        if (url.endsWith("/p1/fluid-entries"))
          return ++reads === 1 ? Response.json(list) : pending.promise;
        return fallback(url, init);
      }),
    );
    render(PatientPage);
    await screen.findByText(STRINGS.fbNone);
    await waitFor(() =>
      expect(document.body.textContent).toContain(
        STRINGS.bannerAllergiesUnknown,
      ),
    );
    await fireEvent.input(screen.getByLabelText(STRINGS.fbAmount), {
      target: { value: "200" },
    });
    allergies = { status: 403, body: { break_glass_offer: true } };
    document.dispatchEvent(new Event("visibilitychange"));
    await waitFor(() => expect(reads).toBe(2));
    expect(screen.queryByText(STRINGS.fbNone)).toBeNull();
    expect(screen.queryByLabelText(STRINGS.fbAmount)).toBeNull();
    pending.resolve(Response.json(list));
    const amount = (await screen.findByLabelText(
      STRINGS.fbAmount,
    )) as HTMLInputElement;
    expect(amount.value).toBe("200");
  });

  it("sends a reader who may still record to the page that asks who the patient is (DR-20)", async () => {
    const link = () =>
      screen
        .queryByRole("link", { name: STRINGS.auTitle })
        ?.getAttribute("href");
    answer = { status: 403, body: { may_write: true } };
    const first = render(PatientPage);
    await waitFor(() => expect(link()).toBe("/en-001/patients/add"));
    first.unmount();
    // Refused while the record is open.
    answer = { status: 200, body: PATIENT };
    render(PatientPage);
    await shown();
    expect(link()).toBeUndefined();
    answer = { status: 403, body: { may_write: true } };
    document.dispatchEvent(new Event("visibilitychange"));
    await waitFor(() => expect(link()).toBe("/en-001/patients/add"));
  });

  it("keeps the record on screen, and says that it may be old, when a later look fails (EC-12)", async () => {
    render(PatientPage);
    await shown();
    answer = { status: 503, body: {} };
    document.dispatchEvent(new Event("visibilitychange"));
    const old = STRINGS.dataMayBeOld.split("{time}")[0]!.trim();
    await waitFor(() => expect(alerts().join(" ")).toContain(old));
    expect(banner()).not.toBeNull();
  });
});

// H-016. Delay the grant until the same page instance has changed charts.
describe("emergency access belongs to the visit that requested it", () => {
  async function requestAccess() {
    allergies = { status: 403, body: { break_glass_offer: true } };
    const pending = Promise.withResolvers<Response>();
    grant = pending.promise;
    const view = render(PatientPage);
    await fireEvent.input(await screen.findByLabelText(STRINGS.glassReason), {
      target: { value: "Synthetic emergency" },
    });
    for (const label of [
      STRINGS.glassThreats.life,
      STRINGS.glassTimes.minutes,
      STRINGS.glassAsks.no,
      STRINGS.glassAck,
    ])
      await fireEvent.click(screen.getByLabelText(label));
    await fireEvent.click(
      screen.getByRole("button", { name: STRINGS.glassOpen }),
    );
    expect(asked.some((url) => url.endsWith("/p1/break-glass"))).toBe(true);
    return {
      unmount: view.unmount,
      async finish() {
        pending.resolve(
          Response.json(
            { expires_at: "2099-01-01T00:00:00Z" },
            { status: 201 },
          ),
        );
        // Settle the fetch, JSON decoding and any reads started by the callback.
        await new Promise((resolve) => setTimeout(resolve, 0));
      },
    };
  }

  const notice = STRINGS.glassOpened.split("{until}")[0]!;
  const reads = () =>
    asked.filter(
      (url) =>
        url.endsWith("/allergies") || url.endsWith("/treatment-refusals"),
    );

  it.each(["another patient", "return", "unmount"])(
    "drops a late grant after %s",
    async (destination) => {
      const access = await requestAccess();
      if (destination === "unmount") access.unmount();
      else {
        page.url.pathname = "/en-001/patients/p2";
        await screen.findByRole("heading", { name: /HILLS/ });
        if (destination === "return") {
          page.url.pathname = "/en-001/patients/p1";
          await screen.findByLabelText(STRINGS.glassReason);
        }
      }
      const before = reads();
      await access.finish();
      expect(document.body.textContent).not.toContain(notice);
      expect(reads()).toEqual(before);
    },
  );

  it("announces a timely grant and reads again", async () => {
    const access = await requestAccess();
    const before = reads().length;
    await access.finish();
    expect(document.body.textContent).toContain(notice);
    expect(reads().length).toBe(before + 2);
  });
});

// H-046. Other staff can record or withdraw a report while this chart is open.
describe("background checks of death reports", () => {
  const row = {
    id: "d1",
    patient_id: "p1",
    version: 1,
    author: "desk",
    recorded_at: "2026-11-02T09:00:00Z",
    assertion: {
      source: "hospital",
      reported_by: { kind: "person", id: "desk" },
      occurred: { kind: "known", at: "2026-11-01" },
      status: "reported",
      reason: "Synthetic report",
    },
  };
  const withdrawn = {
    ...row,
    version: 2,
    assertion: {
      ...row.assertion,
      status: "withdrawn-in-error",
      reason: "Synthetic withdrawal",
    },
  };
  const reported = {
    answer: "asserted",
    status: "reported",
    confirmed: false,
    occurred: "2026-11-01",
    dates_differ: false,
    holds_contact: true,
  };
  const none = { answer: "not-known-to-have-died", holds_contact: false };
  const visible = () => document.dispatchEvent(new Event("visibilitychange"));
  const contains = (text: string) => document.body.textContent?.includes(text);
  const stale = STRINGS.listMayBeOld.split("{time}")[0]!;

  function chart(active = false) {
    const fallback = fetch;
    const bg: (string | null)[] = [];
    const replies = {
      summary: active ? reported : none,
      list: (): Response | Promise<Response> =>
        Response.json({ assertions: active ? [row] : [] }),
    };
    vi.stubGlobal(
      "fetch",
      vi.fn((url: string, init: RequestInit) => {
        if (url.endsWith("/p1/death")) return Response.json(replies.summary);
        if (url.endsWith("/p1/death/assertions")) {
          bg.push(new Headers(init.headers).get("x-ehr-background"));
          return replies.list();
        }
        return fallback(url, init);
      }),
    );
    render(PatientPage);
    return { replies, bg };
  }

  it("updates the warning and list on refocus without resetting a draft, even if the list arrives last", async () => {
    const { replies, bg } = chart();
    await screen.findByText(STRINGS.deathNone);
    await fireEvent.click(
      screen.getByRole("button", { name: STRINGS.deathReport }),
    );
    const input = screen.getByLabelText(
      STRINGS.deathReason,
    ) as HTMLInputElement;
    await fireEvent.input(input, { target: { value: "Draft reason" } });
    const pending = Promise.withResolvers<Response>();
    replies.summary = reported;
    replies.list = () => pending.promise;
    visible();
    await waitFor(() =>
      expect(contains(STRINGS.bannerDeathReported)).toBe(true),
    );
    expect(contains(STRINGS.deathNone)).toBe(false);
    expect(contains(STRINGS.deathCouldNot)).toBe(false);
    pending.resolve(Response.json({ assertions: [row] }));
    await waitFor(() => expect(contains(row.assertion.reason)).toBe(true));
    expect(bg).toEqual([null, "1"]);
    expect(screen.getByLabelText(STRINGS.deathReason)).toBe(input);
    expect(input.value).toBe("Draft reason");
  });

  it("refreshes a withdrawal on the minute and never submits a step against a replacement version", async () => {
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
    try {
      const { replies, bg } = chart(true);
      await fireEvent.click(
        await screen.findByRole("button", {
          name: STRINGS.deathStatuses.verified,
        }),
      );
      const reason = screen.getByLabelText(
        STRINGS.deathReason,
      ) as HTMLInputElement;
      await fireEvent.input(reason, { target: { value: "Draft step" } });
      replies.summary = none;
      replies.list = () => Response.json({ assertions: [withdrawn] });
      await vi.advanceTimersByTimeAsync(60_000);
      await waitFor(() =>
        expect(contains(withdrawn.assertion.reason)).toBe(true),
      );
      expect(bg).toEqual([null, "1"]);
      expect(contains(STRINGS.bannerDeathReported)).toBe(false);
      expect(contains(STRINGS.deathConflict)).toBe(true);
      expect(reason.value).toBe("Draft step");
      expect(
        (
          screen.getByRole("button", {
            name: STRINGS.deathConfirm,
          }) as HTMLButtonElement
        ).disabled,
      ).toBe(true);
    } finally {
      vi.useRealTimers();
    }
  });

  it("does not restore hidden details when a prior refresh completes after a refusal", async () => {
    const { replies } = chart(true);
    await waitFor(() => expect(contains(row.assertion.reason)).toBe(true));
    const pending = Promise.withResolvers<Response>();
    replies.list = () => pending.promise;
    visible();
    replies.list = () => Response.json({}, { status: 403 });
    visible();
    await screen.findByText(STRINGS.deathNotShown);
    pending.resolve(Response.json({ assertions: [row] }));
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(contains(row.assertion.reason)).toBe(false);
    expect(contains(STRINGS.deathNotShown)).toBe(true);
  });

  it("warns on failure, keeps previous details, and clears them on a refusal", async () => {
    const { replies } = chart(true);
    await waitFor(() => expect(contains(row.assertion.reason)).toBe(true));
    replies.list = () => Response.json({}, { status: 503 });
    visible();
    await waitFor(() => expect(contains(stale)).toBe(true));
    expect(contains(row.assertion.reason)).toBe(true);
    replies.list = () => Response.json({}, { status: 403 });
    visible();
    await screen.findByText(STRINGS.deathNotShown);
    expect(contains(row.assertion.reason)).toBe(false);
    expect(contains(stale)).toBe(false);
  });

  it("does not claim an empty list when the new warning stands and the details fail", async () => {
    const { replies } = chart();
    await screen.findByText(STRINGS.deathNone);
    replies.summary = reported;
    replies.list = () => Response.json({}, { status: 500 });
    visible();
    await waitFor(() =>
      expect(contains(STRINGS.bannerDeathReported)).toBe(true),
    );
    expect(contains(STRINGS.deathNone)).toBe(false);
    expect(contains(stale)).toBe(true);
    replies.list = () => Response.json({ assertions: [row] });
    visible();
    await waitFor(() => expect(contains(row.assertion.reason)).toBe(true));
    expect(contains(stale)).toBe(false);
  });
});
