import { readFileSync } from "node:fs";
import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  BALANCE_STATES,
  balanceLines,
  buildFluid,
  emptyFluid,
  FLUID_HOWS,
  fluidFormOf,
  fluidLine,
  instantOf,
  newestFirst,
  noTime,
  WAYS_IN,
  WAYS_OUT,
  type FluidBalance,
  type FluidRecord,
} from "../../src/lib/fluid";
import FluidSection from "../../src/lib/FluidSection.svelte";
import { STRINGS } from "../../src/lib/strings";

const ZONE = "America/New_York";
const URINE: FluidRecord = {
  at: "2026-12-24T08:00:30Z",
  since: "2026-12-24T02:00:00Z",
  route: "urine",
  volume_ml: 450.5,
  how: "measured",
  note: "a note",
  status: "recorded",
};
const UNKNOWN: FluidRecord = {
  at: "2026-12-24T09:00:00Z",
  route: "vomit",
  not_measured_because: "it went on the sheets",
  status: "recorded",
};
const BOTH: FluidBalance = {
  from: "2026-12-23T08:00:00Z",
  to: "2026-12-24T08:00:00Z",
  state: "as-recorded",
  intake: { amounts: 2, estimated: 1, not_measured: 0, total_ml: 900 },
  output: { amounts: 1, estimated: 0, not_measured: 0, total_ml: 1200.5 },
  balance_ml: -300.5,
  across_an_end: 0,
  not_readable: 0,
  completeness: "whole",
};
const NOTHING = { amounts: 0, estimated: 0, not_measured: 0, total_ml: null };

interface Schema {
  enum?: (string | null)[];
  properties?: Record<string, Schema>;
}

describe("the words are the service's (EM-4)", () => {
  const { schemas } = (
    JSON.parse(
      readFileSync(
        "../electronic-health-record-service-with-rust/openapi.json",
        "utf8",
      ),
    ) as { components: { schemas: Record<string, Schema> } }
  ).components;

  it("offers every way in and out that the service takes, and no other", () => {
    const { properties } = schemas.FluidRecord ?? {};
    expect(properties?.route?.enum).toEqual([...WAYS_IN, ...WAYS_OUT]);
    expect(properties?.how?.enum).toEqual([...FLUID_HOWS, null]);
  });

  it("has words for every state of a balance", () => {
    expect(schemas.FluidBalance?.properties?.state?.enum).toEqual([
      ...BALANCE_STATES,
    ]);
  });
});

describe("an entry in words (EM-4, H-111)", () => {
  it("says when, which way, how much and how that was found", () => {
    expect(fluidLine(URINE)).toBe(
      "2026-12-24 02:00 UTC – 2026-12-24 08:00 UTC · Out: Urine · 450.5 mL (Measured) · a note",
    );
  });

  it("says that there is no amount and why, and never a number", () => {
    const line = fluidLine(UNKNOWN);
    expect(line).toContain("Out: Vomit · no amount: it went on the sheets");
    expect(line).not.toContain("mL");
  });

  it("shows a zero that was measured as an amount", () => {
    expect(fluidLine({ ...URINE, volume_ml: 0 })).toContain("0 mL (Measured)");
  });

  it("marks what did not come, and an entry in error", () => {
    expect(fluidLine({ ...UNKNOWN, not_measured_because: null })).toContain(
      "no amount: ?",
    );
    const line = fluidLine({
      ...URINE,
      route: "mouth",
      how: null,
      status: "entered-in-error",
    });
    expect(line).toContain("In: By mouth");
    expect(line).toContain(`(${STRINGS.nuHows["not-recorded"]})`);
    expect(line).toContain(STRINGS.anEnteredInError);
  });

  it("puts the newest first, and a time that cannot be read before it", () => {
    const at = (id: string, time: string) => ({
      id,
      patient_id: "p1",
      version: 1,
      record: { ...UNKNOWN, at: time },
    });
    const sorted = newestFirst([
      at("old", "2026-12-24T09:00:00+02:00"),
      at("bad", "yesterday"),
      at("new", "2026-12-24T08:00:00Z"),
      at("same", "2026-12-24T08:00:00Z"),
    ]);
    expect(sorted.map((e) => e.id)).toEqual(["bad", "new", "same", "old"]);
  });
});

describe("a period in words (EM-4, H-111)", () => {
  it("says how far the numbers can be read before it gives them", () => {
    expect(balanceLines(BOTH)).toEqual([
      STRINGS.fbStates["as-recorded"],
      "In: 900 mL (estimated: 1)",
      "Out: 1200.5 mL",
      "In less out: -300.5 mL",
    ]);
  });

  it("gives no number and no zero for a period with nothing in it", () => {
    const lines = balanceLines({
      ...BOTH,
      state: "not-recorded",
      intake: NOTHING,
      output: NOTHING,
      balance_ml: null,
    });
    expect(lines).toEqual([STRINGS.fbStates["not-recorded"]]);
  });

  it("names everything that is known to be missing, and gives no balance with one side", () => {
    expect(
      balanceLines({
        ...BOTH,
        state: "partial",
        output: { ...NOTHING, not_measured: 2 },
        balance_ml: null,
        across_an_end: 1,
        not_readable: 3,
        completeness: "partial",
        withheld: 4,
      }),
    ).toEqual([
      STRINGS.fbStates.partial,
      STRINGS.rhWithheld.replace("{n}", "4"),
      "crossing the start or the end: 1",
      "could not be read: 3",
      "In: 900 mL (estimated: 1)",
      "Out: no amount (not measured: 2)",
    ]);
  });

  it("says so when the service does not say whether it is whole", () => {
    expect(
      balanceLines({ ...BOTH, state: "partial", completeness: "unstated" })[1],
    ).toBe(STRINGS.rhUnstated);
  });
});

describe("what is sent", () => {
  const NOW = "2026-12-24T10:00:00Z";
  const build = (over: object, zone: string | undefined = ZONE) =>
    buildFluid({ ...fluidFormOf(URINE, zone), ...over }, zone, NOW);
  const problem = (over: object, zone?: string) => {
    const built = build(over, zone);
    return "problem" in built ? built.problem : null;
  };

  it("sends back an entry unchanged as it was, seconds and all, with a zone or none", () => {
    for (const zone of [ZONE, undefined])
      for (const r of [URINE, UNKNOWN])
        expect(buildFluid(fluidFormOf(r, zone), zone, NOW)).toEqual({
          record: r,
        });
  });

  it("names every question with no answer, and guesses none", () => {
    expect(buildFluid(emptyFluid(), ZONE, NOW)).toEqual({
      problem: STRINGS.rfUnanswered.replace(
        "{fields}",
        [STRINGS.fbRoute, STRINGS.fbAmount, STRINGS.fbHow].join(", "),
      ),
    });
  });

  it("sends no zero for an amount that is empty or not a number", () => {
    // "1,000" is a thousand to whoever types it, and 1 to a reader of decimal commas: it is neither (H-111).
    for (const volume of [
      "",
      " ",
      "some",
      "about 200",
      "1,000",
      "1.000",
      "2,500",
    ])
      expect(problem({ volume })).toContain(STRINGS.fbAmount);
    expect(build({ volume: "0" })).toMatchObject({ record: { volume_ml: 0 } });
    expect(build({ volume: "450,5" })).toEqual({ record: URINE });
  });

  it("asks why there is no amount, and then sends the reason alone", () => {
    expect(problem({ known: false, why: " " })).toContain(STRINGS.fbWhy);
    const built = build({ known: false, why: " spilt " });
    expect(built).toMatchObject({ record: { not_measured_because: "spilt" } });
    expect(built).not.toHaveProperty("record.volume_ml");
    expect(built).not.toHaveProperty("record.how");
  });

  it("asks for the name of another way in or out", () => {
    expect(problem({ route: "other-in", note: "" })).toContain(STRINGS.fbNote);
    expect(problem({ route: "other-out", note: "" })).toContain(STRINGS.fbNote);
    expect(problem({ route: "other-out", note: "fistula" })).toBeNull();
  });

  it("reads a typed time in the site's zone, and says which time is not one", () => {
    const typed = { ...noTime(), wall: "2026-12-24T04:00" };
    expect(build({ at: typed, over: false })).toMatchObject({
      record: { at: "2026-12-24T09:00:00Z" },
    });
    expect(build({ over: false })).not.toHaveProperty("record.since");
    expect(problem({ at: noTime() })).toBe(
      `${STRINGS.fbAt}: ${STRINGS.vitalTimeInvalid}`,
    );
    expect(problem({ since: noTime() })).toBe(
      `${STRINGS.fbSince}: ${STRINGS.vitalTimeInvalid}`,
    );
  });

  it("reads no typed time without a zone, and sends the given moment for now", () => {
    const typed = { ...noTime(), wall: "2026-12-24T04:00" };
    expect(instantOf(typed, undefined, NOW)).toEqual({
      problem: STRINGS.siteTimeNoZone,
    });
    expect(instantOf({ ...noTime(), now: true }, undefined, NOW)).toEqual({
      at: NOW,
    });
  });
});

describe("the section", () => {
  let list: unknown;
  let balance: FluidBalance | null;
  let asked: { url: string; method: string; body: unknown }[];
  const stored = (id: string, record: FluidRecord) => ({
    id,
    patient_id: "p1",
    version: 1,
    record,
  });
  beforeEach(() => {
    list = { entries: [stored("f1", URINE)], completeness: "whole" };
    balance = BOTH;
    asked = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (url: string, init?: RequestInit) => {
        const method = init?.method ?? "GET";
        const body = init?.body ? JSON.parse(String(init.body)) : null;
        asked.push({ url, method, body });
        if (url.includes("/balance"))
          return balance
            ? new Response(JSON.stringify(balance))
            : new Response("{}", { status: 500 });
        return method === "GET"
          ? new Response(JSON.stringify(list))
          : new Response("{}", { status: 201 });
      }),
    );
  });
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });
  const show = () =>
    render(FluidSection, { patientId: "p1", entryZone: "UTC" });
  const type = (label: string, value: string) =>
    fireEvent.input(
      screen.getByLabelText(new RegExp(`^${label} \\(site time`)),
      { target: { value } },
    );
  const addUp = async () => {
    await screen.findByRole("heading", { name: STRINGS.fbPeriod });
    await type(STRINGS.fbFrom, "2026-12-23T08:00");
    await type(STRINGS.fbTo, "2026-12-24T08:00");
    await fireEvent.click(
      screen.getByRole("button", { name: STRINGS.fbPeriod }),
    );
  };
  const page = () => document.body.textContent ?? "";

  it("never says that nothing went in or came out, and adds nothing up unasked", async () => {
    list = { entries: [], completeness: "whole" };
    show();
    await screen.findByText(STRINGS.fbNone);
    expect(page()).not.toMatch(/\d mL/);
    expect(asked).toHaveLength(1);
  });

  it("says that entries are withheld, and then not that none is recorded", async () => {
    list = { entries: [], completeness: "partial", withheld: 1 };
    show();
    await screen.findByText(STRINGS.rhWithheld.replace("{n}", "1"));
    expect(page()).not.toContain(STRINGS.fbNone);
  });

  it("says how many entries there are when it does not show them all", async () => {
    list = {
      entries: Array.from({ length: 12 }, (_, i) => stored(`f${i}`, URINE)),
      completeness: "whole",
    };
    show();
    const more = await screen.findByRole("button", {
      name: "Show all 12 entries",
    });
    expect(screen.getAllByRole("listitem")).toHaveLength(10);
    await fireEvent.click(more);
    expect(screen.getAllByRole("listitem")).toHaveLength(12);
  });

  it("asks for the period's times and has no default, and reads nothing without them", async () => {
    show();
    await screen.findByRole("heading", { name: STRINGS.fbPeriod });
    const button = screen.getByRole("button", { name: STRINGS.fbPeriod });
    await fireEvent.click(button);
    await screen.findByText(`${STRINGS.fbFrom}: ${STRINGS.vitalTimeInvalid}`);
    await type(STRINGS.fbFrom, "2026-12-24T08:00");
    await fireEvent.click(button);
    await screen.findByText(`${STRINGS.fbTo}: ${STRINGS.vitalTimeInvalid}`);
    await type(STRINGS.fbTo, "2026-12-24T08:00");
    await fireEvent.click(button);
    await screen.findByText(STRINGS.fbEndFirst);
    expect(asked).toHaveLength(1);
  });

  async function fillEntry() {
    await fireEvent.change(screen.getByLabelText(STRINGS.fbRoute), {
      target: { value: "mouth" },
    });
    await fireEvent.click(screen.getAllByLabelText(STRINGS.timeNow)[1]!);
    await fireEvent.input(screen.getByLabelText(STRINGS.fbAmount), {
      target: { value: "200" },
    });
    await fireEvent.change(screen.getByLabelText(STRINGS.fbHow), {
      target: { value: "estimated" },
    });
  }

  it("sends a correction with the version its form was filled from, after the list was read again (ERV-6)", async () => {
    const plain = vi.mocked(fetch).getMockImplementation()!;
    vi.mocked(fetch).mockImplementation(async (url, init) =>
      String(url).endsWith("/labels") && !init?.method?.startsWith("P")
        ? Response.json({ labels: [], acts: [] })
        : plain(url, init),
    );
    show();
    await fireEvent.click(
      await screen.findByRole("button", { name: STRINGS.plChange }),
    );
    // Somebody else corrects it meanwhile, and putting a label on it reads the list again.
    list = {
      entries: [{ ...stored("f1", { ...URINE, volume_ml: 777 }), version: 2 }],
      completeness: "whole",
    };
    await fireEvent.click(screen.getByRole("button", { name: STRINGS.elOpen }));
    const pick = async (id: string) => {
      await waitFor(() => expect(document.getElementById(id)).not.toBeNull());
      const select = document.getElementById(id) as HTMLSelectElement;
      await fireEvent.change(select, {
        target: { value: select.options[1]!.value },
      });
    };
    await pick("el-add-f1");
    await pick("el-add-basis-f1");
    const reads = () =>
      asked.filter((a) => a.method === "GET" && a.url.endsWith("-entries"))
        .length;
    const before = reads();
    await fireEvent.click(screen.getByRole("button", { name: STRINGS.elAdd }));
    await waitFor(() => expect(reads()).toBeGreaterThan(before));
    await waitFor(() => expect(document.body.textContent).toContain("777 mL"));
    await fireEvent.input(screen.getByLabelText(STRINGS.plWhy), {
      target: { value: "misread" },
    });
    await fireEvent.click(
      screen.getByRole("button", { name: STRINGS.rfSaveChange }),
    );
    await waitFor(() =>
      expect(asked.find((a) => a.method === "PUT")?.body).toMatchObject({
        expected_version: 1,
      }),
    );
  });

  it.each(["FluidSection", "NutritionSection", "VaccinationsSection"])(
    "%s saves a correction against the version in its form",
    (name) => {
      const text = readFileSync(
        `${process.cwd()}/src/lib/${name}.svelte`,
        "utf8",
      );
      expect(text).toContain("const s = changing ?? listed;");
    },
  );

  it("retries an uncertain save with the same key and time after a recheck", async () => {
    const { rerender } = show();
    await screen.findByLabelText(STRINGS.fbAmount);
    await fillEntry();
    const send = () =>
      fireEvent.click(screen.getByRole("button", { name: STRINGS.fbRecord }));
    const clock = vi.spyOn(Date, "now");
    try {
      clock.mockReturnValue(Date.parse("2026-12-24T09:00:00Z"));
      vi.mocked(fetch).mockResolvedValueOnce(
        Response.json({}, { status: 503 }),
      );
      await send();
      await screen.findByText(STRINGS.saveUnknown);
      clock.mockReturnValue(Date.parse("2026-12-24T09:03:00Z"));
      await rerender({ patientId: "p1", entryZone: "UTC", refresh: "recheck" });
      await screen.findByLabelText(STRINGS.fbAmount);
      await send();
      await screen.findByText(STRINGS.rfSaved);
      const posts = vi
        .mocked(fetch)
        .mock.calls.filter(([, init]) => init?.method === "POST")
        .map(([, init]) => ({
          key: new Headers(init?.headers).get("idempotency-key"),
          body: init?.body,
        }));
      expect(posts).toHaveLength(2);
      expect(posts[0]?.key).toBeTruthy();
      expect(posts[0]?.body).toContain("2026-12-24T09:00:00Z");
      expect(posts[1]).toEqual(posts[0]);
    } finally {
      clock.mockRestore();
    }
  });

  it("shows the period with its times, and drops it when an entry is added", async () => {
    show();
    await addUp();
    await screen.findByText(STRINGS.fbStates["as-recorded"]);
    expect(asked.at(-1)?.url).toContain(
      "/fluid-entries/balance?from=2026-12-23T08%3A00%3A00Z&to=2026-12-24T08%3A00%3A00Z",
    );
    expect(page()).toContain("2026-12-23 08:00 UTC – 2026-12-24 08:00 UTC");
    expect(page()).toContain("In less out: -300.5 mL");

    await fillEntry();
    await fireEvent.click(
      screen.getByRole("button", { name: STRINGS.fbRecord }),
    );
    await screen.findByText(STRINGS.rfSaved);
    expect(asked.find((a) => a.method === "POST")?.body).toMatchObject({
      record: { route: "mouth", volume_ml: 200, how: "estimated" },
    });
    expect(page()).not.toContain("In less out");
  });

  it("says that it could not read the balance, and shows no number", async () => {
    balance = null;
    show();
    await addUp();
    await screen.findByText(STRINGS.wsUnreadable);
    expect(page()).not.toContain("In less out");
  });

  const amount = () =>
    screen.getByLabelText(STRINGS.fbAmount) as HTMLInputElement;

  it("keeps only new input when recording without seeing the list, and forgets it on denial", async () => {
    const { rerender } = show();
    await addUp();
    await screen.findByText(STRINGS.fbStates["as-recorded"]);
    await fireEvent.input(amount(), { target: { value: "200" } });
    vi.mocked(fetch).mockResolvedValueOnce(
      Response.json({ may_write: true }, { status: 403 }),
    );
    await rerender({
      patientId: "p1",
      entryZone: "UTC",
      refresh: "write-only",
    });
    await screen.findByText(STRINGS.writeUnseen);
    expect(page()).not.toContain("a note");
    expect(page()).not.toContain("In less out");
    expect(amount().value).toBe("200");

    vi.mocked(fetch).mockResolvedValueOnce(
      Response.json({ code: "not_viewable" }, { status: 403 }),
    );
    await rerender({ patientId: "p1", entryZone: "UTC", refresh: "denied" });
    await screen.findByText(STRINGS.partNotViewable);
    expect(screen.queryByLabelText(STRINGS.fbAmount)).toBeNull();
    await rerender({ patientId: "p1", entryZone: "UTC", refresh: "reopened" });
    await screen.findByLabelText(STRINGS.fbAmount);
    expect(amount().value).toBe("");
  });

  it("never turns a correction into a new entry when a stored row becomes private", async () => {
    const { rerender } = show();
    await fireEvent.click(
      await screen.findByRole("button", { name: STRINGS.plChange }),
    );
    expect(amount().value).toBe("450.5");
    vi.mocked(fetch).mockResolvedValueOnce(
      Response.json({ may_write: true }, { status: 403 }),
    );
    await rerender({
      patientId: "p1",
      entryZone: "UTC",
      refresh: "write-only",
    });
    await screen.findByText(STRINGS.writeUnseen);
    expect(page()).not.toContain("a note");
    expect(amount().value).toBe("");
  });

  it("keeps nothing of the last patient", async () => {
    const { rerender } = show();
    await addUp();
    await screen.findByText(STRINGS.fbStates["as-recorded"]);
    await fireEvent.input(amount(), { target: { value: "200" } });
    list = { entries: [], completeness: "whole" };
    await rerender({ patientId: "p2" });
    await screen.findByText(STRINGS.fbNone);
    expect(amount().value).toBe("");
    expect(page()).not.toContain("a note");
    expect(page()).not.toContain("In less out");
  });
});
