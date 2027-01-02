import { expect, test } from "vitest";
import {
  parseBundle,
  parseCamIcu,
  parseSofa,
  SOFA_NUMBERS,
} from "../../src/lib/icu.js";

function form(fields: Record<string, string>): FormData {
  const data = new FormData();
  for (const [k, v] of Object.entries(fields)) data.set(k, v);
  return data;
}

test("an empty SOFA form sends nothing: a blank is never zero or false", () => {
  const parsed = parseSofa(
    form({
      platelets_10e9_per_l: "",
      respiratory_support: "",
      catecholamines: "  ",
    }),
  );
  expect(parsed.body).toEqual({});
  expect(parsed.invalid).toEqual([]);
});

test("zero and false are kept", () => {
  expect(
    parseSofa(form({ urine_ml_per_day: "0", respiratory_support: "false" }))
      .body,
  ).toEqual({ urine_ml_per_day: 0, respiratory_support: false });
});

test("what is not a plain decimal is refused and shown again", () => {
  for (const field of SOFA_NUMBERS) {
    for (const bad of ["7o", "0x10", "1e3", "-5", "37,5", "Infinity"]) {
      const parsed = parseSofa(form({ [field]: bad }));
      expect(parsed.invalid, `${field} ${bad}`).toEqual([field]);
      expect(parsed.values[field]).toBe(bad);
      expect(parsed.body).toEqual({});
    }
  }
});

test("the Glasgow Coma Scale is a whole number of one or two digits", () => {
  expect(parseSofa(form({ glasgow_coma_scale: "7" })).body).toEqual({
    glasgow_coma_scale: 7,
  });
  for (const bad of ["7.5", "-1", "123", "x"])
    expect(parseSofa(form({ glasgow_coma_scale: bad })).invalid).toEqual([
      "glasgow_coma_scale",
    ]);
});

test("no catecholamine running is every rate at zero; unknown sends nothing", () => {
  expect(parseSofa(form({ catecholamines: "none" })).body.vasopressors).toEqual(
    {
      dopamine: 0,
      dobutamine: 0,
      epinephrine: 0,
      norepinephrine: 0,
    },
  );
  expect(parseSofa(form({})).body.vasopressors).toBeUndefined();
});

test("when one is running every rate must be typed: a blank is not zero", () => {
  const parsed = parseSofa(
    form({ catecholamines: "given", norepinephrine: "0.2", dopamine: "0" }),
  );
  expect(parsed.invalid).toEqual(["dobutamine", "epinephrine"]);
  expect(parsed.body.vasopressors).toBeUndefined();
  const whole = parseSofa(
    form({
      catecholamines: "given",
      dopamine: "0",
      dobutamine: "0",
      epinephrine: "0",
      norepinephrine: "0.2",
    }),
  );
  expect(whole.invalid).toEqual([]);
  expect(whole.body.vasopressors).toEqual({
    dopamine: 0,
    dobutamine: 0,
    epinephrine: 0,
    norepinephrine: 0.2,
  });
});

test("one said to be running with every rate zero is a contradiction", () => {
  const parsed = parseSofa(
    form({
      catecholamines: "given",
      dopamine: "0",
      dobutamine: "0.0",
      epinephrine: "0",
      norepinephrine: "0",
    }),
  );
  expect(parsed.invalid).toEqual([
    "dopamine",
    "dobutamine",
    "epinephrine",
    "norepinephrine",
  ]);
  expect(parsed.body.vasopressors).toBeUndefined();
});

test("CAM-ICU keeps false and leaves a blank out", () => {
  expect(
    parseCamIcu(
      form({ rass: "-4", inattention: "false", disorganised_thinking: "" }),
    ).body,
  ).toEqual({ rass: -4, inattention: false });
});

test("a RASS outside -5 to +4 is refused", () => {
  for (const bad of ["5", "-6", "1.5", "x"])
    expect(parseCamIcu(form({ rass: bad })).invalid).toEqual(["rass"]);
  for (const good of ["-5", "0", "4"])
    expect(parseCamIcu(form({ rass: good })).invalid).toEqual([]);
});

test("a bundle element left blank is left out, and done needs no reason", () => {
  const parsed = parseBundle(
    form({ a_pain: "", b_awakening_and_breathing: "done" }),
  );
  expect(parsed.body).toEqual({ b_awakening_and_breathing: "Done" });
  expect(parsed.invalid).toEqual([]);
});

test("not done and not applicable need a reason, and it is sent with them", () => {
  expect(parseBundle(form({ e_mobility: "not_done" })).invalid).toEqual([
    "e_mobility_reason",
  ]);
  expect(
    parseBundle(
      form({ e_mobility: "not_applicable", e_mobility_reason: "   " }),
    ).invalid,
  ).toEqual(["e_mobility_reason"]);
  expect(
    parseBundle(
      form({ e_mobility: "not_done", e_mobility_reason: "spine not cleared" }),
    ).body,
  ).toEqual({ e_mobility: { NotDone: { reason: "spine not cleared" } } });
  expect(
    parseBundle(
      form({ f_family: "not_applicable", f_family_reason: "no family" }),
    ).body,
  ).toEqual({ f_family: { NotApplicable: { reason: "no family" } } });
});

test("a rate typed while none is said to be running stops the calculation", () => {
  for (const catecholamines of ["none", ""]) {
    const parsed = parseSofa(
      form({ catecholamines, norepinephrine: "0.5", dopamine: "0" }),
    );
    expect(parsed.invalid, catecholamines).toEqual(["norepinephrine"]);
    expect(parsed.body.vasopressors).toBeUndefined();
    // What was typed stays, so the contradiction can be seen and put right.
    expect(parsed.values.norepinephrine).toBe("0.5");
    expect(parsed.values.dopamine).toBe("0");
  }
  const zeros = parseSofa(
    form({ catecholamines: "none", norepinephrine: "0.00" }),
  );
  expect(zeros.invalid).toEqual([]);
  expect(zeros.values.norepinephrine).toBe("0.00");
});

test("a number too large to hold is refused, not sent as nothing", () => {
  const huge = "9".repeat(400);
  const parsed = parseSofa(form({ urine_ml_per_day: huge }));
  expect(parsed.invalid).toEqual(["urine_ml_per_day"]);
  expect(parsed.body).toEqual({});
  expect(
    parseSofa(form({ catecholamines: "given", norepinephrine: huge })).invalid,
  ).toContain("norepinephrine");
});
