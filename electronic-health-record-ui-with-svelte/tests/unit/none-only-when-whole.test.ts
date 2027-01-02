import { cleanup, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import PastList from "../../src/lib/PastList.svelte";
import PatientAmendments from "../../src/lib/PatientAmendments.svelte";
import ProblemListSection from "../../src/lib/ProblemListSection.svelte";
import ProblemsGlance from "../../src/lib/ProblemsGlance.svelte";
import RelativeHistorySection from "../../src/lib/RelativeHistorySection.svelte";
import { STRINGS } from "../../src/lib/strings";

// H-016: a list that failed to load, or was not sent whole, never reads as "nothing here".
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const partial = {
  entries: [],
  completeness: "partial" as const,
  withheld: 2,
  summary: { state: "recorded" },
};

const answers = (by: (url: string) => [number, unknown]) =>
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string) => {
      const [status, body] = by(url);
      return new Response(JSON.stringify(body), { status });
    }),
  );

describe("a list that is not whole", () => {
  it("is not said to be empty on the summary", () => {
    render(ProblemsGlance, {
      problems: { status: 200, body: partial } as never,
      patientId: "p1",
      headingId: "h",
    });
    expect(screen.getByText(/2 more withheld/)).toBeTruthy();
    expect(screen.queryByText(STRINGS.anNone)).toBeNull();
  });

  it("is not said to be empty on the patient's page", async () => {
    answers(() => [200, partial]);
    render(ProblemListSection, { patientId: "p1" });
    await screen.findByText(/2 more withheld/);
    expect(screen.queryByText(STRINGS.anNone)).toBeNull();
    cleanup();
    render(RelativeHistorySection, { patientId: "p1" });
    screen.getByRole("button", { name: STRINGS.rhOpen }).click();
    await screen.findByText(/2 more withheld/);
    expect(screen.queryByText(STRINGS.anNone)).toBeNull();
  });

  it("is not said to have had nothing stored at a past time", () => {
    const past = {
      id: "h",
      name: "Problems",
      at: "2026-01-01T00:00:00Z",
      zone: "UTC",
      patientId: "p1",
      status: 200,
      lines: [],
    };
    render(PastList, { ...past, whole: false });
    expect(screen.queryByText(STRINGS.asNone)).toBeNull();
    cleanup();
    render(PastList, past);
    expect(screen.getByText(STRINGS.asNone)).toBeTruthy();
  });
});

describe("asking for a correction when the record did not all load", () => {
  const load = (observations: number, allergies: number) =>
    answers((url) => {
      if (url.includes("/amendments")) return [200, { amendments: [] }];
      if (url.includes("/observations"))
        return [observations, { observations: [] }];
      return [allergies, { allergies: [], summary: { state: "not-recorded" } }];
    });

  it.each([
    [500, 500],
    [500, 200],
    [200, 500],
  ])("says so (%i, %i), and never that there is nothing", async (o, a) => {
    load(o, a);
    render(PatientAmendments, { patientId: "p1" });
    expect(await screen.findByText(STRINGS.askSomeNotLoaded)).toBeTruthy();
    expect(screen.queryByText(STRINGS.askNoReadings)).toBeNull();
  });

  it("says there is nothing only when both loaded", async () => {
    load(200, 200);
    render(PatientAmendments, { patientId: "p1" });
    expect(await screen.findByText(STRINGS.askNoReadings)).toBeTruthy();
    expect(screen.queryByText(STRINGS.askSomeNotLoaded)).toBeNull();
  });
});
