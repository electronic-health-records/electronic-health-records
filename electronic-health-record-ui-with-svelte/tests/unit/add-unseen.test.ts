import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import AddPage from "../../src/routes/patients/add/+page.svelte";
import { setDefaultPurpose } from "../../src/lib/api";
import { STRINGS } from "../../src/lib/strings";

// DR-20, H-107, H-108: adding to the record of a patient whom no search finds. Only the network is replaced.
vi.mock("$app/state", () => ({
  page: {
    params: {},
    data: { locale: "en-001" },
    url: new URL("http://x/en-001/patients/add"),
  },
}));

const MATCH = {
  result: "match",
  id: "p1",
  site_time_zone: "UTC",
  site_time_zone_set: true,
};
let confirmed: { status: number; body: unknown };
let read: { status: number; body: unknown };
let lists: { status: number; body: unknown } | null;
let sent: { method: string; url: string; body: unknown; purpose?: string }[];
beforeEach(() => {
  confirmed = { status: 200, body: MATCH };
  read = { status: 403, body: { may_write: true } };
  lists = null;
  sent = [];
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string, init?: RequestInit) => {
      const method = init?.method ?? "GET";
      const reply = ({ status, body }: { status: number; body: unknown }) =>
        new Response(JSON.stringify(body), { status });
      if (method === "GET")
        return reply(lists && !url.endsWith("/p1") ? lists : read);
      sent.push({
        method,
        url,
        body: JSON.parse(String(init?.body)),
        purpose: (init?.headers as Record<string, string>)["x-purpose-of-use"],
      });
      return url.endsWith("/confirm")
        ? reply(confirmed)
        : reply({
            status: 201,
            body: { id: "e1", version: 1, withheld: "legal-reasons" },
          });
    }),
  );
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const type = (label: string, value: string) =>
  fireEvent.input(screen.getByLabelText(label), { target: { value } });
const press = (name: string) =>
  fireEvent.click(screen.getByRole("button", { name }));
async function check(number = "943 476 5919") {
  await type(STRINGS.family, "Rivers");
  await type(STRINGS.given, "Morgan");
  await type(STRINGS.birthDate, "1980-02-14");
  await type(STRINGS.nationalNumber, number);
  await press(STRINGS.auCheck);
}
const forms = () => document.querySelectorAll("form").length;

// Hold the first reply at one stage of confirmation, leaving subsequent checks free.
function hold(path: string) {
  const pending = Promise.withResolvers<Response>();
  const request = globalThis.fetch;
  let held = false;
  const fetcher = vi.fn((url: string, init?: RequestInit) => {
    if (!held && url.endsWith(path)) {
      held = true;
      return pending.promise;
    }
    return request(url, init);
  });
  vi.stubGlobal("fetch", fetcher);
  return { fetcher, resolve: pending.resolve, waiting: () => held };
}
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

describe("adding to a record that the reader may not see", () => {
  it("asks for all four, and sends nothing before they are there", async () => {
    render(AddPage);
    await check(" ");
    screen.getByText(STRINGS.auMissing);
    expect(sent).toEqual([]);
  });

  it("says no match and no more, whatever the reason, and offers no form", async () => {
    confirmed.body = { result: "no_match" };
    render(AddPage);
    await check();
    await screen.findByText(STRINGS.auNoMatch);
    expect(sent.map((s) => s.body)).toEqual([
      {
        family: "Rivers",
        given: "Morgan",
        birth_date: "1980-02-14",
        identifier: "https://fhir.nhs.uk/Id/nhs-number|9434765919",
      },
    ]);
    expect(forms()).toBe(1);
    expect(document.body.textContent).not.toContain(STRINGS.auMatch);
  });

  it("clears a no-match notice without sending anything on an edit", async () => {
    confirmed.body = { result: "no_match" };
    render(AddPage);
    await check();
    await screen.findByText(STRINGS.auNoMatch);
    await type(STRINGS.birthDate, "1980-02-15");
    expect(screen.queryByText(STRINGS.auNoMatch)).toBeNull();
    expect(sent).toHaveLength(1);
  });

  it.each(["edit", "return", "leave"])(
    "drops a late identity confirmation after %s before it can read the record",
    async (action) => {
      const pending = hold("/confirm");
      const { unmount } = render(AddPage);
      await check();
      expect(pending.waiting()).toBe(true);
      if (action === "leave") unmount();
      else {
        await type(STRINGS.given, "Robin");
        if (action === "return") await type(STRINGS.given, "Morgan");
      }
      pending.resolve(Response.json(MATCH));
      await settle();
      expect(pending.fetcher).toHaveBeenCalledTimes(1);
      expect(screen.queryByText(STRINGS.auMatch)).toBeNull();
    },
  );

  it.each([200, 403, 500])(
    "ignores a late %i access response when the national number changed",
    async (status) => {
      const pending = hold("/p1");
      render(AddPage);
      await check();
      await waitFor(() => expect(pending.waiting()).toBe(true));
      await type(STRINGS.nationalNumber, "");
      pending.resolve(
        Response.json(
          status === 200
            ? {
                id: "p1",
                version: 1,
                author: "synthetic",
                patient: {
                  names: [],
                  identifiers: [],
                  addresses: [],
                  telecom: [],
                },
              }
            : { may_write: true },
          { status },
        ),
      );
      await settle();
      expect(pending.fetcher).toHaveBeenCalledTimes(2);
      expect(screen.queryByText(STRINGS.auMatch)).toBeNull();
      expect(screen.queryByRole("alert")).toBeNull();
      expect(screen.queryByRole("link", { name: STRINGS.open })).toBeNull();
      expect(forms()).toBe(1);
    },
  );

  it("another patient can be checked immediately and a previous read cannot reopen a form for the same id", async () => {
    const pending = hold("/p1/allergies");
    render(AddPage);
    await check();
    // Let the other sections finish while the allergy check remains outstanding.
    await screen.findByLabelText(STRINGS.referralRecipient);
    expect(pending.waiting()).toBe(true);
    await press(STRINGS.auAnother);
    expect(
      screen.getByRole<HTMLButtonElement>("button", { name: STRINGS.auCheck })
        .disabled,
    ).toBe(false);
    lists = { status: 503, body: {} };
    await check();
    const failed = `${STRINGS.bannerAllergies}: ${STRINGS.allergyLoadFailed}`;
    await screen.findByText(failed);
    pending.resolve(Response.json({ may_write: true }, { status: 403 }));
    await settle();
    expect(screen.queryByLabelText(STRINGS.allergySubstance)).toBeNull();
    screen.getByText(failed);
  });

  it("asks as treatment whatever the picker says, since the service answers for nothing else (ERV-1)", async () => {
    setDefaultPurpose("operations");
    try {
      render(AddPage);
      await check();
      await screen.findByText(STRINGS.auMatch);
      expect(sent.map((s) => s.purpose)).toEqual(["treatment"]);
    } finally {
      setDefaultPurpose(undefined);
    }
  });

  it("says that allergies and refusals of treatment could not be read, where their forms would be (ERV-5)", async () => {
    lists = { status: 503, body: {} };
    render(AddPage);
    await check();
    await screen.findByText(STRINGS.auMatch);
    await screen.findByText(STRINGS.allergyLoadFailed, { exact: false });
    await screen.findByText(STRINGS.refusalLoadFailed, { exact: false });
  });

  it("offers the forms on a match, shows only what was typed, and records an allergy", async () => {
    render(AddPage);
    await check();
    await screen.findByText(STRINGS.auMatch);
    screen.getByText("Rivers");
    // Every section says that something may be recorded already, and none says that there is nothing.
    await waitFor(() =>
      expect(
        screen.getAllByText(STRINGS.writeUnseen).length,
      ).toBeGreaterThanOrEqual(10),
    );
    expect(screen.queryByText(STRINGS.allergyNone)).toBeNull();
    // Nothing that changes who the patient is, or joins records.
    for (const name of [STRINGS.identityEdit, STRINGS.mergeTitle])
      expect(screen.queryByRole("heading", { name })).toBeNull();
    await type(STRINGS.allergySubstance, "penicillin");
    await press(STRINGS.allergyAdd);
    await waitFor(() =>
      expect(sent.at(-1)).toMatchObject({
        method: "POST",
        url: "/api/proxy/api/patients/p1/allergies",
        body: { allergy: { substance: "penicillin" } },
      }),
    );
    await screen.findByText(STRINGS.allergySaved);
    // The id is in no address and no storage.
    expect(location.href).not.toContain("p1");
    expect(JSON.stringify({ ...localStorage, ...sessionStorage })).not.toMatch(
      /p1|Rivers|9434765919/,
    );
  });

  it("leaves nothing of one patient when the next is checked", async () => {
    render(AddPage);
    await check();
    await screen.findByText(STRINGS.auMatch);
    await press(STRINGS.auAnother);
    expect(document.body.textContent).not.toContain("Rivers");
    expect(forms()).toBe(1);
    expect(
      (screen.getByLabelText(STRINGS.family) as HTMLInputElement).value,
    ).toBe("");
  });

  it("opens the record instead for somebody who may read it", async () => {
    read = {
      status: 200,
      body: {
        id: "p1",
        version: 1,
        author: "a",
        patient: { names: [], identifiers: [], addresses: [], telecom: [] },
      },
    };
    render(AddPage);
    await check();
    await screen.findByText(STRINGS.auReadable, { exact: false });
    expect(
      screen.getByRole("link", { name: STRINGS.open }).getAttribute("href"),
    ).toBe("/en-001/patients/p1");
    expect(forms()).toBe(0);
  });

  it.each([
    [500, {}, STRINGS.error],
    [200, { result: "perhaps" }, STRINGS.error],
    [403, {}, STRINGS.forbidden],
  ])("offers no form when the answer is %i %j", async (status, body, words) => {
    confirmed = { status, body };
    render(AddPage);
    await check();
    await screen.findByText(words);
    expect(forms()).toBe(1);
    expect(document.body.textContent).not.toContain(STRINGS.auMatch);
  });

  it("offers no form when nobody can say whether the record may be written", async () => {
    read = { status: 403, body: {} };
    render(AddPage);
    await check();
    await screen.findByText(STRINGS.forbidden);
    expect(forms()).toBe(1);
  });
});
