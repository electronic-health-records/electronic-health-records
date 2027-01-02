// CPFE-T3: the `/board` page's new "Record a segment" panel. The
// repository methods it calls (`TbaRepository.recordSegment`/`.setClock`)
// already had URL/body pins in `tba.test.ts`; what was untested is the
// PAGE itself — that picking an instance, filling the form, and
// submitting actually reaches those methods with the right payload, that
// the waste/category pairing guard blocks a bad submit client-side
// (mirroring the service's `tba.rs::validate_segment_fields` rule), and
// that the start/stop clock buttons fire.
//
// `+page.svelte` builds its repositories at module scope via
// `CarePathwayRepository.withFetch()` / `TbaRepository.withFetch()`
// (no injectable fetch), which binds `globalThis.fetch` once at *module
// import* time (`ApiClient`'s constructor). So the stub must be in place
// before the page module is first imported — done once, below, via a
// top-level `await import()` after `vi.stubGlobal` — and the page module
// is imported exactly once for the whole file (never re-imported via
// `vi.resetModules()`, which was tried and breaks Svelte 5's component
// effect context across the two module instances that then exist).
// Per-test behaviour varies through a reassignable handler instead.

import { describe, it, expect, afterEach, vi, beforeAll } from "vitest";
import { render, cleanup, fireEvent, waitFor } from "@testing-library/svelte";

vi.mock("$app/environment", () => ({ browser: false }));

const PATHWAY_PID = "22222222-2222-4222-8222-222222222222";
const INSTANCE_PID = "33333333-3333-4333-8333-333333333333";
const SUBJECT = "person:44444444-4444-4444-8444-444444444444";

const INSTANCE = {
  pid: INSTANCE_PID,
  pathway_pid: PATHWAY_PID,
  subject_ref: SUBJECT,
  status: "active",
  urgency: "urgent",
  enrolled_on: "2026-06-01",
  next_review_on: null,
  closed_on: null,
  closure_reason: null,
  outcome: null,
};

type Call = { path: string; method: string; body: unknown };

const IPAT_INSTRUMENT = {
  id: "ipat",
  name: "Intensive care Psychological Assessment Tool (IPAT)",
  category: "mental_health",
  administration: "clinician",
  min: 0,
  max: 20,
  screen_at: 7,
  citation: "Wade DM et al. Crit Care 2014;18:519",
  licence: "unconfirmed",
  licence_note: "Published in an open-access journal.",
  loinc: null,
};

/** Reassigned per test; the stubbed global `fetch` always delegates here. */
let calls: Call[] = [];
/** When set, there is a second pathway, and its instances are answered by this. */
let second: (() => Response) | null = null;
const OTHER_PID = "55555555-5555-4555-8555-555555555555";
let measureOverride: ((body: unknown) => Response) | null = null;
/** When set, answers every segment and clock request. */
let refusal: (() => Response) | null = null;

function jsonResponse(body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status: 200,
    headers: { "content-type": "application/json" },
  });
}

/** Answers the page's boot calls (refs, caseload, instruments, instances) plus segment & measure POSTs. */
async function defaultHandler(
  input: RequestInfo | URL,
  init?: RequestInit,
): Promise<Response> {
  const path = new URL(String(input)).pathname;
  const method = init?.method ?? "GET";
  const body = init?.body ? JSON.parse(String(init.body)) : undefined;
  calls.push({ path, method, body });
  if (refusal && /\/(segments|clock)$/.test(path)) return refusal();

  if (path.endsWith("/api/proxy/api/care-pathways") && method === "GET") {
    return jsonResponse([
      { pid: PATHWAY_PID, name: "Suspected stroke" },
      ...(second ? [{ pid: OTHER_PID, name: "Hip fracture" }] : []),
    ]);
  }
  if (
    second &&
    path.endsWith(`/api/proxy/api/care-pathways/${OTHER_PID}/instances`)
  ) {
    return second();
  }
  if (path.endsWith("/api/proxy/api/instances/caseload")) {
    return jsonResponse({ note: "derived", total: 1 });
  }
  if (
    path.endsWith("/api/proxy/api/instances/instruments") &&
    method === "GET"
  ) {
    return jsonResponse({
      note: "A screen is not a diagnosis.",
      instruments: [IPAT_INSTRUMENT],
    });
  }
  if (path.endsWith(`/api/proxy/api/care-pathways/${PATHWAY_PID}/instances`)) {
    return jsonResponse([INSTANCE]);
  }
  if (
    path.endsWith(`/api/proxy/api/instances/${INSTANCE_PID}/segments`) &&
    method === "POST"
  ) {
    return jsonResponse({ pid: "seg-1", ...(body as object) });
  }
  if (
    path.endsWith(`/api/proxy/api/instances/${INSTANCE_PID}/clock`) &&
    method === "POST"
  ) {
    return jsonResponse({ ok: true });
  }
  if (
    path.endsWith(`/api/proxy/api/instances/${INSTANCE_PID}/measures`) &&
    method === "POST"
  ) {
    if (measureOverride) return measureOverride(body);
    const payload = body as { value_numeric: number; instrument?: string };
    return jsonResponse({
      id: 1,
      instance_pid: INSTANCE_PID,
      name: IPAT_INSTRUMENT.name,
      value_numeric: payload.value_numeric,
      value_text: null,
      unit: null,
      recorded_on: "2026-06-15",
      instrument: payload.instrument ?? null,
      screen_positive: payload.value_numeric >= 7,
    });
  }
  return new Response(JSON.stringify({ error: "unhandled" }), { status: 404 });
}

// Bound once, before the page module (below) is ever imported.
vi.stubGlobal(
  "fetch",
  vi.fn((input: RequestInfo | URL, init?: RequestInit) =>
    defaultHandler(input, init),
  ),
);

// A single import for the whole file — see the header comment on why a
// second (`vi.resetModules()`-forced) import breaks Svelte's runtime.
const { default: BoardPage } =
  await import("../../src/routes/board/+page.svelte");

beforeAll(() => {
  calls = [];
});

afterEach(() => {
  cleanup();
  calls = [];
  measureOverride = null;
  refusal = null;
  second = null;
});

/** Render the page and wait for `onMount`'s instance fetch to land. */
async function renderBoard() {
  const view = render(BoardPage);
  await waitFor(() =>
    expect(
      (
        view.container.querySelector(
          '[data-testid="segment-instance"]',
        ) as HTMLSelectElement | null
      )?.options.length,
    ).toBeGreaterThan(1),
  );
  return view;
}

describe("/board record-segment panel", () => {
  it("blocks a segment submit with no instance selected", async () => {
    const { getByText, container } = await renderBoard();

    const form = container.querySelector("form")!;
    const label = container.querySelector(
      "input[type=text]",
    ) as HTMLInputElement;
    await fireEvent.input(label, { target: { value: "MRI" } });
    const startedAt = container.querySelector(
      'input[type="datetime-local"]',
    ) as HTMLInputElement;
    await fireEvent.input(startedAt, {
      target: { value: "2026-01-01T09:00" },
    });

    await fireEvent.submit(form);
    expect(getByText("Select an instance first.")).toBeTruthy();
  });

  it("blocks an unnecessary-waste segment submit with no waste chosen", async () => {
    const { container, getByText } = await renderBoard();

    const instanceSelect = container.querySelector(
      '[data-testid="segment-instance"]',
    ) as HTMLSelectElement;
    await fireEvent.change(instanceSelect, {
      target: { value: INSTANCE_PID },
    });

    const selects = container.querySelectorAll("form select");
    const categorySelect = selects[1] as HTMLSelectElement; // Stage, Category, Waste
    await fireEvent.change(categorySelect, {
      target: { value: "unnecessary_non_value_adding" },
    });

    const label = container.querySelector(
      "input[type=text]",
    ) as HTMLInputElement;
    await fireEvent.input(label, { target: { value: "Wait for scan" } });
    const startedAt = container.querySelector(
      'input[type="datetime-local"]',
    ) as HTMLInputElement;
    await fireEvent.input(startedAt, {
      target: { value: "2026-01-01T09:00" },
    });

    await fireEvent.submit(container.querySelector("form")!);
    expect(
      getByText(
        "Waste is required on an unnecessary non-value-adding segment.",
      ),
    ).toBeTruthy();
  });

  it("records a value-adding segment (waste forced to null) and shows success", async () => {
    const { container, getByText } = await renderBoard();

    const instanceSelect = container.querySelector(
      '[data-testid="segment-instance"]',
    ) as HTMLSelectElement;
    await fireEvent.change(instanceSelect, {
      target: { value: INSTANCE_PID },
    });

    const label = container.querySelector(
      "input[type=text]",
    ) as HTMLInputElement;
    await fireEvent.input(label, { target: { value: "Scan" } });
    const startedAt = container.querySelector(
      'input[type="datetime-local"]',
    ) as HTMLInputElement;
    await fireEvent.input(startedAt, {
      target: { value: "2026-01-01T09:00" },
    });

    await fireEvent.submit(container.querySelector("form")!);

    await waitFor(() => expect(getByText(/recorded\./)).toBeTruthy());

    const posted = calls.find((c) =>
      c.path.endsWith(`/api/instances/${INSTANCE_PID}/segments`),
    );
    expect(posted?.method).toBe("POST");
    expect(posted?.body).toMatchObject({
      label: "Scan",
      stage: "treatment",
      category: "value_adding",
      waste: null,
      ended_at: null,
    });
    expect((posted?.body as { started_at: string }).started_at).toMatch(
      /^\d{4}-\d{2}-\d{2}T/,
    );
  });

  it("start/stop clock buttons call setClock and disable until an instance is picked", async () => {
    const { container, getByText } = await renderBoard();

    const buttons = Array.from(
      container.querySelectorAll(
        '[data-testid="record-segment-panel"] .row button',
      ),
    ) as HTMLButtonElement[];
    const [startBtn, stopBtn] = buttons;
    if (!startBtn || !stopBtn) throw new Error("clock buttons did not render");
    expect(startBtn.disabled).toBe(true);
    expect(stopBtn.disabled).toBe(true);

    const instanceSelect = container.querySelector(
      '[data-testid="segment-instance"]',
    ) as HTMLSelectElement;
    await fireEvent.change(instanceSelect, {
      target: { value: INSTANCE_PID },
    });
    expect(startBtn.disabled).toBe(false);

    await fireEvent.click(startBtn);
    await waitFor(() => expect(getByText("Clock started.")).toBeTruthy());

    const posted = calls.find((c) =>
      c.path.endsWith(`/api/instances/${INSTANCE_PID}/clock`),
    );
    expect(posted?.method).toBe("POST");
    expect(posted?.body).toEqual({ event: "start" });
  });
});

describe("/board record-segment panel: every field, and refusals", () => {
  const pick = (el: Element | null | undefined, value: string) => {
    if (!el) throw new Error("the field did not render");
    return fireEvent.change(el, { target: { value } });
  };
  const type = (el: Element | null | undefined, value: string) => {
    if (!el) throw new Error("the field did not render");
    return fireEvent.input(el, { target: { value } });
  };

  /** A wasteful, finished segment with every optional field filled. */
  async function fillSegment(container: HTMLElement) {
    await pick(
      container.querySelector('[data-testid="segment-instance"]'),
      INSTANCE_PID,
    );
    const form = container.querySelector("form")!;
    const selects = form.querySelectorAll("select");
    await pick(selects[1], "unnecessary_non_value_adding");
    await pick(selects[2], "waiting");
    const times = form.querySelectorAll('input[type="datetime-local"]');
    await type(times[0], "2026-01-01T09:00");
    await type(times[1], "2026-01-01T10:30");
    const texts = Array.from(
      form.querySelectorAll('input[type="text"], input:not([type]), textarea'),
    );
    for (const [i, el] of texts.entries()) await type(el, `  text ${i}  `);
    return { form, texts: texts.length };
  }

  it("sends the waste, the end and the trimmed optional fields", async () => {
    const { container, getByText } = await renderBoard();
    const { form, texts } = await fillSegment(container);
    expect(texts).toBe(4);
    await fireEvent.submit(form);
    await waitFor(() => expect(getByText(/recorded\./)).toBeTruthy());

    const posted = calls.find((c) => c.path.endsWith("/segments"));
    expect(posted?.body).toMatchObject({
      label: "text 0",
      category: "unnecessary_non_value_adding",
      waste: "waiting",
      actor_ref: "text 1",
      location_ref: "text 2",
      note: "text 3",
      ended_at: new Date("2026-01-01T10:30").toISOString(),
    });
  });

  it("shows a refused segment and keeps what was typed", async () => {
    refusal = () =>
      new Response(JSON.stringify({ title: "x", detail: "segment overlaps" }), {
        status: 422,
        headers: { "content-type": "application/problem+json" },
      });
    const { container, getByText } = await renderBoard();
    const { form } = await fillSegment(container);
    await fireEvent.submit(form);
    await waitFor(() => expect(getByText(/segment overlaps/)).toBeTruthy());
    expect(
      (form.querySelector("input[type=text]") as HTMLInputElement).value,
    ).toContain("text 0");
  });

  it("stops the clock, and says when the service refuses to", async () => {
    const { container, getByText } = await renderBoard();
    await pick(
      container.querySelector('[data-testid="segment-instance"]'),
      INSTANCE_PID,
    );
    await fireEvent.click(getByText("Stop clock"));
    await waitFor(() => expect(getByText("Clock stopped.")).toBeTruthy());
    expect(calls.find((c) => c.path.endsWith("/clock"))?.body).toEqual({
      event: "stop",
    });

    refusal = () =>
      new Response(
        JSON.stringify({ title: "x", detail: "clock not running" }),
        {
          status: 422,
          headers: { "content-type": "application/problem+json" },
        },
      );
    await fireEvent.click(getByText("Stop clock"));
    await waitFor(() => expect(getByText(/clock not running/)).toBeTruthy());
  });
});

describe("/board record-measure instrument picker (TI-5)", () => {
  it("calls a score under the threshold negative", async () => {
    const { container, getByTestId } = await renderBoard();
    await fireEvent.change(getByTestId("measure-instance"), {
      target: { value: INSTANCE_PID },
    });
    await fireEvent.change(getByTestId("measure-instrument"), {
      target: { value: "ipat" },
    });
    await fireEvent.input(getByTestId("measure-score"), {
      target: { value: "3" },
    });
    await fireEvent.submit(
      container.querySelector('[data-testid="measure-form"]')!,
    );
    await waitFor(() =>
      expect(getByTestId("measure-success").textContent).toContain(
        "Screen negative",
      ),
    );
  });

  it("renders instrument metadata and refuses out-of-range scores client-side without POSTing", async () => {
    const { container, getByTestId } = await renderBoard();

    await fireEvent.change(getByTestId("measure-instance"), {
      target: { value: INSTANCE_PID },
    });
    await fireEvent.change(getByTestId("measure-instrument"), {
      target: { value: "ipat" },
    });

    expect(getByTestId("instrument-meta").textContent).toContain("0–20");
    expect(getByTestId("instrument-meta").textContent).toContain("7");

    await fireEvent.input(getByTestId("measure-score"), {
      target: { value: "25" },
    });
    await fireEvent.submit(
      container.querySelector('[data-testid="measure-form"]')!,
    );

    expect(getByTestId("measure-error").textContent).toContain("0–20");
    expect(calls.filter((c) => c.path.endsWith("/measures"))).toHaveLength(0);
  });

  it("posts an in-range instrument score and displays server-derived screen_positive", async () => {
    const { container, getByTestId } = await renderBoard();

    await fireEvent.change(getByTestId("measure-instance"), {
      target: { value: INSTANCE_PID },
    });
    await fireEvent.change(getByTestId("measure-instrument"), {
      target: { value: "ipat" },
    });
    await fireEvent.input(getByTestId("measure-score"), {
      target: { value: "12" },
    });
    await fireEvent.submit(
      container.querySelector('[data-testid="measure-form"]')!,
    );

    await waitFor(() =>
      expect(getByTestId("measure-success").textContent).toContain(
        "Screen positive",
      ),
    );
    const posted = calls.find((c) => c.path.endsWith("/measures"));
    expect(posted?.method).toBe("POST");
    expect(posted?.body).toMatchObject({
      instrument: "ipat",
      value_numeric: 12,
    });
  });

  it("surfaces a server 422 refusal verbatim while staying server-authoritative", async () => {
    measureOverride = () =>
      new Response(
        JSON.stringify({
          title: "unprocessable_entity",
          detail: "instrument `ipat` rejected by policy",
        }),
        {
          status: 422,
          headers: { "content-type": "application/problem+json" },
        },
      );

    const { container, getByTestId } = await renderBoard();
    await fireEvent.change(getByTestId("measure-instance"), {
      target: { value: INSTANCE_PID },
    });
    await fireEvent.change(getByTestId("measure-instrument"), {
      target: { value: "ipat" },
    });
    await fireEvent.input(getByTestId("measure-score"), {
      target: { value: "9" },
    });
    await fireEvent.submit(
      container.querySelector('[data-testid="measure-form"]')!,
    );

    await waitFor(() =>
      expect(getByTestId("measure-error").textContent).toContain(
        "rejected by policy",
      ),
    );
  });
});

describe("/board changing the pathway", () => {
  const pick = async (
    view: Awaited<ReturnType<typeof renderBoard>>,
    testId: string,
  ) =>
    fireEvent.change(view.getByTestId(testId), {
      target: { value: INSTANCE_PID },
    });
  const toOther = async (view: Awaited<ReturnType<typeof renderBoard>>) =>
    fireEvent.change(view.container.querySelector("select")!, {
      target: { value: OTHER_PID },
    });

  it("drops the person chosen on the pathway left, so nothing is recorded against them", async () => {
    second = () =>
      jsonResponse([
        { ...INSTANCE, pid: "other", subject_ref: "person:other" },
      ]);
    const view = await renderBoard();
    await pick(view, "segment-instance");
    await pick(view, "measure-instance");
    await toOther(view);
    await waitFor(() =>
      expect(view.getByTestId("segment-instance").textContent).toContain(
        "person:other",
      ),
    );
    expect(
      (view.getByTestId("segment-instance") as HTMLSelectElement).value,
    ).toBe("");
    expect(
      (view.getByTestId("measure-instance") as HTMLSelectElement).value,
    ).toBe("");
    await fireEvent.submit(view.container.querySelector("form")!);
    expect(view.getByText("Select an instance first.")).toBeTruthy();
    expect(calls.filter((c) => c.method === "POST")).toEqual([]);
  });

  it("shows the board again when a pathway loads after one that failed", async () => {
    second = () =>
      new Response(JSON.stringify({ error: "down" }), { status: 503 });
    const view = await renderBoard();
    await toOther(view);
    await waitFor(() =>
      expect(view.queryByTestId("instance-board")).toBeNull(),
    );
    await fireEvent.change(view.container.querySelector("select")!, {
      target: { value: PATHWAY_PID },
    });
    await waitFor(() =>
      expect(view.queryByTestId("instance-board")).not.toBeNull(),
    );
  });
});
