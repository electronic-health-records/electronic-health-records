import { expect, test } from "vitest";
import { parseForm } from "../../src/lib/news2.js";

function form(fields: Record<string, string>): FormData {
  const data = new FormData();
  for (const [k, v] of Object.entries(fields)) data.set(k, v);
  return data;
}

test("an empty field is left out and never sent as zero or false", () => {
  const { observations, invalid } = parseForm(
    form({ pulse: "", spo2: "  ", pregnant: "", consciousness: "" }),
  );
  expect(observations).toEqual({});
  expect(invalid).toEqual([]);
});

test("zero and false are kept", () => {
  expect(
    parseForm(form({ pulse: "0", pregnant: "false" })).observations,
  ).toEqual({ pulse: 0, pregnant: false });
});

test("what is not a plain decimal is refused and shown again", () => {
  for (const bad of ["7o", "0x10", "1e3", "-5", "37,5", "Infinity"]) {
    const parsed = parseForm(form({ temperature: bad }));
    expect(parsed.invalid, bad).toEqual(["temperature"]);
    expect(parsed.values.temperature).toBe(bad);
    expect(parsed.observations).toEqual({});
  }
  expect(parseForm(form({ age_years: "40.5" })).invalid).toEqual(["age_years"]);
});
