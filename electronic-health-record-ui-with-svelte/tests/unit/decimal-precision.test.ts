import { cleanup, render } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { parseJsonPreservingDecimals } from "../../src/lib/api";
import {
  enteredInErrorRecord,
  formatDecimalText,
  formToRequest,
  loadObservations,
  parseDecimal,
  rangeText,
  valueText,
} from "../../src/lib/vitals";
import {
  loadResults,
  valueText as resultValueText,
} from "../../src/lib/results";
import {
  detailText,
  loadVaccinations,
  vaccinationLine,
} from "../../src/lib/vaccinations";

const pageState = vi.hoisted(() => ({
  params: { id: "p1" },
  data: { locale: "en-001", signIn: { enabled: false, name: "Dr A" } },
  url: new URL("http://x/en-001/patients/p1/summary"),
}));
vi.mock("$app/state", () => ({ page: pageState }));

import ResultsSection from "../../src/lib/ResultsSection.svelte";
import VaccinationsSection from "../../src/lib/VaccinationsSection.svelte";
import SummaryPage from "../../src/routes/patients/[id]/summary/+page.svelte";

// EH-25: a recorded decimal (5.10, 0.50) keeps its trailing zero through REST JSON, the screen, and print.
describe("recorded decimal precision to screen and print (EH-25)", () => {
  beforeEach(() => {
    vi.restoreAllMocks();
  });

  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  it("keeps trailing zeros when serialising and parsing vital signs and ranges", async () => {
    expect(parseDecimal("5.10")).toBe("5.10");
    expect(parseDecimal("5,10")).toBe("5.10");
    expect(parseDecimal("not-a-number")).toBeNull();
    expect(formatDecimalText("5.10")).toBe("5.10");
    expect(formatDecimalText("1200.50")).toBe("1,200.50");
    expect(formatDecimalText("-0.50")).toBe("-0.50");
    expect(formatDecimalText("odd")).toBe("odd");

    const built = formToRequest({
      vital: "weight",
      value: "5.10",
      noValue: false,
      absentReason: "",
      low: "3.50",
      high: "5.30",
      measuredAt: "2026-12-30T09:00",
      siteZone: "UTC",
    });
    expect(built.ok).toBe(true);
    if (built.ok) {
      const wire = JSON.stringify(built.record);
      expect(wire).toContain('"value":5.10');
      expect(wire).toContain('"low":3.50');
      expect(wire).toContain('"high":5.30');
    }

    const rawResponse = JSON.stringify({
      observations: [
        {
          id: "o1",
          patient_id: "p1",
          version: 1,
          author: "clinician",
          recorded_at: "2026-12-30T09:01:00Z",
          site_zone: "UTC",
          code: "29463-7",
          value: (
            JSON as unknown as { rawJSON: (s: string) => unknown }
          ).rawJSON("5.10"),
          unit: "kg",
          range: {
            low: (
              JSON as unknown as { rawJSON: (s: string) => unknown }
            ).rawJSON("3.50"),
            high: (
              JSON as unknown as { rawJSON: (s: string) => unknown }
            ).rawJSON("5.30"),
          },
          critical: {
            low: (
              JSON as unknown as { rawJSON: (s: string) => unknown }
            ).rawJSON("2.00"),
          },
          effective_at: "2026-12-30T09:00:00Z",
          status: "final",
          flag: "normal",
        },
      ],
      amendment_notices: {},
    });

    const parsed = parseJsonPreservingDecimals(rawResponse) as {
      observations: [
        { value_text: string; range: { low_text: string; high_text: string } },
      ];
    };
    expect(parsed.observations[0].value_text).toBe("5.10");
    expect(parsed.observations[0].range.low_text).toBe("3.50");
    expect(parsed.observations[0].range.high_text).toBe("5.30");

    vi.stubGlobal(
      "fetch",
      vi.fn(async () => new Response(rawResponse, { status: 200 })),
    );
    const loaded = await loadObservations("p1");
    expect(loaded.status).toBe(200);
    const obs = loaded.observations![0];
    expect(valueText(obs)).toContain("5.10 kg");
    expect(rangeText(obs.range)).toContain("3.50");
    expect(rangeText(obs.range)).toContain("5.30");

    const retracted = JSON.stringify(enteredInErrorRecord(obs));
    expect(retracted).toContain('"value":5.10');
    expect(retracted).toContain('"low":3.50');
    expect(retracted).toContain('"high":5.30');
    expect(retracted).toContain('"low":2.00');
  });

  it("keeps 5.10 on the printable summary page and results section, and 0.50 on the vaccinations section", async () => {
    const rawJson = (s: string) =>
      (JSON as unknown as { rawJSON: (x: string) => unknown }).rawJSON(s);

    vi.stubGlobal(
      "fetch",
      vi.fn(async (input: RequestInfo | URL) => {
        const url = String(input);
        if (url.endsWith("/patients/p1")) {
          return new Response(
            JSON.stringify({
              id: "p1",
              version: 1,
              author: "dr-a",
              site_time_zone: "UTC",
              site_time_zone_set: true,
              photo_version: null,
              photo_record_version: 1,
              replaces: [],
              merges: [],
              patient: {
                names: [{ family: "Ng", given: ["Li"] }],
                birth_date: "2026-01-01",
                identifiers: [],
                addresses: [],
                telecom: [],
              },
            }),
            { status: 200 },
          );
        }
        if (url.endsWith("/observations")) {
          return new Response(
            JSON.stringify({
              observations: [
                {
                  id: "o1",
                  patient_id: "p1",
                  version: 1,
                  author: "clinician",
                  recorded_at: "2026-12-30T09:01:00Z",
                  site_zone: "UTC",
                  code: "29463-7",
                  value: rawJson("5.10"),
                  unit: "kg",
                  effective_at: "2026-12-30T09:00:00Z",
                  status: "final",
                  flag: null,
                },
              ],
              amendment_notices: {},
            }),
            { status: 200 },
          );
        }
        if (url.endsWith("/results")) {
          return new Response(
            JSON.stringify({
              results: [
                {
                  current: {
                    id: "r1",
                    patient_id: "p1",
                    version: 1,
                    reason: null,
                    result: {
                      test: "Serum potassium",
                      value: "5.10",
                      unit: "mmol/L",
                      status: "final",
                      issued: "2026-12-30T09:00:00Z",
                    },
                  },
                  sign_off: "unsigned",
                  last_sign_off: null,
                  signed_version: null,
                },
              ],
            }),
            { status: 200 },
          );
        }
        if (url.endsWith("/vaccinations")) {
          return new Response(
            JSON.stringify({
              entries: [
                {
                  id: "v1",
                  patient_id: "p1",
                  version: 1,
                  record: {
                    outcome: "given",
                    vaccine: "Polio vaccine",
                    against: ["polio"],
                    on: "2026-12-30",
                    evidence: "given-here",
                    batch: "B1",
                    dose: "0.50 mL",
                    status: "recorded",
                  },
                },
              ],
              completeness: "whole",
            }),
            { status: 200 },
          );
        }
        if (url.endsWith("/death")) {
          return new Response(
            JSON.stringify({ reported: false, records: [] }),
            { status: 200 },
          );
        }
        return new Response(
          JSON.stringify({
            allergies: [],
            adjustments: [],
            refusals: [],
            implants: [],
            entries: [],
            completeness: "whole",
          }),
          { status: 200 },
        );
      }),
    );

    // 1. Printable summary page (/patients/[id]/summary, includes PrintNote) keeps 5.10 kg.
    const summary = render(SummaryPage);
    await vi.waitFor(() =>
      expect(summary.container.textContent).toContain("5.10 kg"),
    );
    cleanup();

    // 2. Results section (printed on /patients/[id]) keeps 5.10 mmol/L.
    const resLoad = await loadResults("p1");
    expect(resultValueText(resLoad.data![0].current.result)).toContain(
      "5.10 mmol/L",
    );
    const results = render(ResultsSection, {
      props: { patientId: "p1", siteZone: "UTC" },
    });
    await vi.waitFor(() =>
      expect(results.container.textContent).toContain("5.10 mmol/L"),
    );
    cleanup();

    // 3. Vaccinations section (printed on /patients/[id]) keeps 0.50 mL.
    const vxLoad = await loadVaccinations("p1");
    expect(detailText(vxLoad.data!.entries[0].record)).toContain("0.50 mL");
    expect(vaccinationLine(vxLoad.data!.entries[0].record)).toContain(
      "0.50 mL",
    );
    const vx = render(VaccinationsSection, {
      props: { patientId: "p1", siteZone: "UTC" },
    });
    await vi.waitFor(() =>
      expect(vx.container.textContent).toContain("0.50 mL"),
    );
  });
});
