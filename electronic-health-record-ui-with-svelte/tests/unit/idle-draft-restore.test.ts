import { cleanup, fireEvent, render } from "@testing-library/svelte";
import { createRawSnippet, mount, unmount, type Component } from "svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const pageState = vi.hoisted(() => ({
  params: {},
  data: { locale: "en-001", signIn: {} as Record<string, unknown> },
  url: new URL("http://x/en-001/patients/p1"),
}));
vi.mock("$app/state", () => ({ page: pageState }));
vi.mock("$app/navigation", () => ({
  afterNavigate: vi.fn(),
  beforeNavigate: vi.fn(),
  goto: vi.fn(),
}));
vi.mock("$app/env", () => ({ browser: true }));

import Layout from "../../src/routes/+layout.svelte";
import BreakGlassSection from "../../src/lib/BreakGlassSection.svelte";
import RefusalSection from "../../src/lib/RefusalSection.svelte";
import VitalsSection from "../../src/lib/VitalsSection.svelte";
import { STORAGE_KEY } from "../../src/lib/idle-draft";
import { noteActivity } from "../../src/lib/idle";
import { STRINGS } from "../../src/lib/strings";

// AD-51, H-025, H-115: what comes back after an idle sign-out is what was there, or the page says what is not.
const sent: { url: string; body: unknown }[] = [];

beforeEach(() => {
  sent.length = 0;
  sessionStorage.clear();
  vi.useFakeTimers({ now: 1_000_000_000 });
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string, init?: RequestInit) => {
      if (init?.method === "POST")
        sent.push({ url: String(url), body: JSON.parse(String(init.body)) });
      return new Response("{}", { status: 404 });
    }),
  );
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
  sessionStorage.clear();
});

/** The real layout around one real component, as `subject` on the patient's page. */
function show(component: Component<never>, props: object) {
  pageState.data = {
    locale: "en-001",
    signIn: { enabled: true, subject: "a", name: "Dr A", idleSeconds: 900 },
  };
  noteActivity(Date.now());
  return render(Layout, {
    children: createRawSnippet(() => ({
      render: () => "<div></div>",
      setup: (target) => {
        const c = mount(component as Component<object>, { target, props });
        return () => void unmount(c);
      },
    })),
  });
}
const tick = () => vi.advanceTimersByTimeAsync(0);
const get = <T extends Element>(selector: string) =>
  document.querySelector<T>(selector)!;
/** The label's own control: a test must not depend on the ids the fix gives. */
const control = (label: string) =>
  [...document.querySelectorAll("label")]
    .find((l) => l.textContent?.trim() === label)!
    .querySelector("input")!;
async function type(selector: string, value: string) {
  const el = get<HTMLInputElement>(selector);
  await fireEvent.focusIn(el);
  await fireEvent.input(el, { target: { value } });
}
async function choose(selector: string, value: string) {
  const el = get<HTMLSelectElement>(selector);
  await fireEvent.focusIn(el);
  await fireEvent.change(el, { target: { value } });
  await fireEvent.input(el);
}
/** The idle limit is reached: the page hides and the typing is kept. */
async function idle() {
  noteActivity(Date.now() - 800_000);
  await vi.advanceTimersByTimeAsync(120_000);
}
/** The same person is back on the same page, and long enough has passed for late fields. */
async function back(component: Component<never>, props: object) {
  cleanup();
  show(component, props);
  await tick();
  await vi.advanceTimersByTimeAsync(10_000);
}
const submit = async () => {
  const forms = document.querySelectorAll("main form");
  await fireEvent.submit(forms[forms.length - 1]!);
  await tick();
};

const refusal = RefusalSection as unknown as Component<never>;
const stands = {
  id: "r1",
  version: 1,
  refusal: {
    kind: "spoken-now",
    treatment: "blood",
    state: "stands",
    identity: "certain",
  },
};
const refusalProps = () => ({
  patientId: "p1",
  data: { refusals: [stands] },
  onchange: () => {},
  entryZone: "Pacific/Auckland",
});

describe("a draft restored after an idle sign-out (AD-51, H-115)", () => {
  it("sends a refusal as it was ticked, not as the form starts", async () => {
    show(refusal, refusalProps());
    await tick();
    await type("#rf-what", "no blood");
    await choose("#rf-kind", "spoken-now");
    await choose("#rf-said", "patient");
    for (const label of [STRINGS.rfUncertain, STRINGS.allergyLate]) {
      const box = control(label);
      await fireEvent.focusIn(box);
      await fireEvent.click(box);
    }
    await idle();
    await back(refusal, refusalProps());
    expect(control(STRINGS.rfUncertain).checked).toBe(true);
    expect(control(STRINGS.allergyLate).checked).toBe(true);
    await fireEvent.click(
      [...document.querySelectorAll("button")].find(
        (b) => b.textContent?.trim() === STRINGS.rfNotKnownRest,
      )!,
    );
    await type("#rf-late-when", "2026-12-30T10:00");
    await submit();
    expect(sent).toHaveLength(1);
    expect(sent[0]!.body).toMatchObject({ refusal: { identity: "uncertain" } });
  });

  it("shows what was typed in a form that is closed again, and keeps it until dismissed", async () => {
    show(refusal, refusalProps());
    await tick();
    await fireEvent.click(
      [...document.querySelectorAll("button")].find(
        (b) => b.textContent?.trim() === STRINGS.rfDoubt,
      )!,
    );
    await tick();
    await type("#rf-why", "the card names a sister");
    await idle();
    await back(refusal, refusalProps());
    expect(document.querySelector("#rf-why")).toBeNull();
    const alert = document.querySelector('[data-testid="draft-lost"]');
    expect(alert?.textContent).toContain("the card names a sister");
    expect(sessionStorage.getItem(STORAGE_KEY)).toContain(
      "the card names a sister",
    );
    await fireEvent.click(alert!.querySelector("button")!);
    expect(document.querySelector('[data-testid="draft-lost"]')).toBeNull();
    expect(sessionStorage.getItem(STORAGE_KEY)).toBeNull();
  });

  it.each([[true], [false]])(
    "never chooses a radio that was rejected (focus on click: %s)",
    async (focus) => {
      const glass = BreakGlassSection as unknown as Component<never>;
      const props = { patientId: "p1", onopened: () => {} };
      show(glass, props);
      await tick();
      const radio = (value: string) =>
        get<HTMLInputElement>(`input[name="glass-threat"][value="${value}"]`);
      for (const value of ["life", "neither", "life"]) {
        if (focus) await fireEvent.focusIn(radio(value));
        await fireEvent.click(radio(value));
      }
      await idle();
      await back(glass, props);
      expect(radio("life").checked).toBe(true);
      expect(radio("neither").checked).toBe(false);
      await type("#glass-reason", "collapsed");
      for (const sel of [
        'input[name="glass-time"][value="hours"]',
        'input[name="glass-ask"][value="no"]',
      ])
        await fireEvent.click(get(sel));
      const boxes = document.querySelectorAll<HTMLInputElement>(
        'main input[type="checkbox"]',
      );
      await fireEvent.click(boxes[boxes.length - 1]!);
      await submit();
      expect(sent[0]!.body).toMatchObject({ emergency: { threat: "life" } });
    },
  );
});

describe("a vital-sign correction cut off by an idle sign-out (H-115)", () => {
  it("is listed, and never put into a new entry", async () => {
    const vitals = VitalsSection as unknown as Component<never>;
    const row = {
      id: "o1",
      patient_id: "p1",
      site_zone: "UTC",
      flag: null,
      version: 1,
      code: "8310-5",
      value: 38.5,
      unit: "Cel",
      status: "final",
      effective_at: "2026-07-01T06:15:00Z",
      author: "dr-a",
      recorded_at: "2026-07-01T06:16:00Z",
    };
    vi.stubGlobal(
      "fetch",
      vi.fn(async (url: string) =>
        String(url).includes("observations")
          ? new Response(JSON.stringify({ observations: [row] }), {
              status: 200,
            })
          : new Response("{}", { status: 404 }),
      ),
    );
    const props = { patientId: "p1", siteZone: "UTC", entryZone: "UTC" };
    show(vitals, props);
    await tick();
    await tick();
    await fireEvent.click(
      [...document.querySelectorAll("button")].find(
        (b) => b.textContent?.trim() === STRINGS.vitalCorrect,
      )!,
    );
    await tick();
    const box = () =>
      [...document.querySelectorAll("label")].find((l) =>
        l.textContent?.trim().startsWith(STRINGS.vitalValueLabel),
      )!.control as HTMLInputElement;
    await type(`#${box().id}`, "35.8");
    await idle();
    await back(vitals, props);
    expect(box().value).toBe("");
    const alert = document.querySelector('[data-testid="draft-lost"]');
    expect(alert?.textContent).toContain("35.8");
  });
});
