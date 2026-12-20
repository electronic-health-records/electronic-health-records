import { describe, expect, it } from "vitest";
import {
  claimBody,
  finding,
  measuresBody,
  minorUnits,
  money,
  planBody,
  scaled,
} from "../../src/lib/forms.ts";

const claim = {
  claim: "c1",
  patient: "p1",
  currency: "GBP",
  on: "2026-03-10",
  insurer: "i1",
  cover_status: "",
  date_1: "2026-03-02",
  system_1: "other",
  code_1: "visit",
  quantity_1: "1",
  amount_1: "10",
  // The untouched slots still send their first values.
  system_2: "opcs4",
  quantity_2: "1",
};

describe("amounts", () => {
  it.each([
    ["12.5", 1250],
    ["0.07", 7],
    [" 19.99 ", 1999],
    ["999999999999.99", 99999999999999],
  ])("reads %s", (text, minor) => expect(minorUnits(text)).toBe(minor));

  it.each(["", "-1", "1,000", "1.234", "1e3", "ten"])("refuses %j", (text) =>
    expect(minorUnits(text)).toBeNull(),
  );

  it("shows minor units, credits included", () => {
    expect(money({ minor: 7, currency: "GBP" })).toBe("£0.07");
    expect(money({ minor: -123456, currency: "GBP" })).toBe("-£1,234.56");
  });

  it("puts the decimals back in a scaled figure", () => {
    expect(scaled(9500, 2)).toBe("95.00");
    expect(scaled(5, 2)).toBe("0.05");
    expect(scaled(305, 1)).toBe("30.5");
  });
});

describe("claims", () => {
  it("leaves out an untouched line and sends an unknown status as null", () => {
    const read = claimBody(claim);
    expect(read).toMatchObject({
      ok: true,
      body: {
        claim: {
          lines: [
            {
              id: "1",
              code: { system: { other: "local" }, code: "visit" },
              amount: { minor: 1000, currency: "GBP" },
            },
          ],
        },
        coverage: { status: null, valid_from: null },
        rules: { diagnosis_required: false, filing_limit_days: null },
      },
    });
    expect(read.ok && (read.body.claim as { lines: [] }).lines).toHaveLength(1);
  });

  it("names each field it could not read", () => {
    const read = claimBody({
      ...claim,
      patient: " ",
      amount_1: "lots",
      code_2: "x",
    });
    expect(read.ok ? [] : Object.keys(read.errors).sort()).toEqual([
      "amount_1",
      "amount_2",
      "date_2",
      "patient",
    ]);
  });
});

it("a plan and the measures name what is missing", () => {
  expect(planBody({ currency: "GBP" })).toMatchObject({
    ok: false,
    errors: { balance: expect.any(String), count: expect.any(String) },
  });
  expect(measuresBody({ currency: "XXX" })).toMatchObject({
    ok: false,
    errors: { currency: "Choose a currency", sent: expect.any(String) },
  });
});

it("says a finding in words, and shows one it does not know", () => {
  expect(finding({ "eligibility-unknown": ["status", "valid-from"] })).toEqual({
    text: "Whether the person was covered is not known. Missing: the cover's status and the cover's first day.",
    warns: false,
  });
  expect(finding({ "same-as": "1" }).warns).toBe(true);
  expect(finding("brand-new")).toEqual({ text: "brand-new", warns: false });
});
