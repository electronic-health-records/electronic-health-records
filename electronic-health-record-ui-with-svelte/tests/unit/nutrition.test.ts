import { readFileSync } from "node:fs";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import NutritionSection from "../../src/lib/NutritionSection.svelte";
import {
  appliedText,
  buildNutrition,
  DEFINITIONS,
  emptyNutrition,
  FOUND,
  HOWS,
  MUSCLES,
  nutritionFormOf,
  nutritionLine,
  REFERENCES,
  SEEN,
  type Applied,
  type NutritionRecord,
} from "../../src/lib/nutrition";
import { STRINGS } from "../../src/lib/strings";

const FULL: NutritionRecord = {
  assessed_on: "2026-02-01",
  weight_kg: 61.4,
  weight_how: "measured",
  height_cm: 171,
  earlier: { kg: 67.5, on: "2025-11-02", how: "estimated" },
  reference: "general",
  muscle: "not-reduced",
  reduced_intake: "yes",
  inflammation: "not-assessed",
  screening: { tool: "a tool", result: "two", found: "at-risk" },
  note: "a note",
  status: "recorded",
};
const MET: Applied = {
  id: "n1",
  version: 1,
  bmi: 21,
  weight_change: { state: "changed", percent: -9, days: 91, estimated: true },
  outcome: "met",
  stage: "at-least-moderate",
  missing: [],
};

interface Schema {
  enum?: (string | null)[];
  description?: string;
  properties?: Record<string, Schema>;
}

describe("the words are the service's (EM-3)", () => {
  const { properties } = (
    JSON.parse(
      readFileSync(
        "../electronic-health-record-service-with-rust/openapi.json",
        "utf8",
      ),
    ) as { components: { schemas: Record<string, Schema> } }
  ).components.schemas.NutritionRecord;
  const field = (name: string) => properties?.[name] ?? {};

  it("offers every answer that the service takes, and no other", () => {
    expect(field("muscle").enum).toEqual([...MUSCLES]);
    expect(field("reduced_intake").enum).toEqual([...SEEN]);
    expect(field("inflammation").enum).toEqual([...SEEN]);
    expect(field("weight_how").enum).toEqual([...HOWS, null]);
    expect(field("reference").enum).toEqual([...REFERENCES, null]);
    expect(field("screening").properties?.found?.enum).toEqual([...FOUND]);
  });

  it("shows the report's own definitions, word for word", () => {
    for (const [name, words] of Object.entries(DEFINITIONS))
      // The data dictionary's sentence comes first, then the report's, whole (DQ-53).
      expect(field(name).description?.endsWith(words), name).toBe(true);
  });
});

describe("an assessment in words (EM-3, H-110)", () => {
  it("says what was not looked at, and never says no for it", () => {
    const line = nutritionLine(FULL);
    expect(line.startsWith("2026-02-01 · 61.4 kg (Measured) · 171 cm")).toBe(
      true,
    );
    expect(line).toContain("Inflammation: Not assessed");
    expect(line).toContain("Eating or absorbing less: Yes");
    expect(line).toContain("a tool: two (At risk)");
    expect(line).toContain("67.5 kg (Estimated, or as the person said)");
  });

  it("gives the reason for a weight or a height that is not there", () => {
    const line = nutritionLine({
      ...FULL,
      weight_kg: null,
      weight_how: null,
      weight_not_known_because: "in traction",
      height_cm: null,
      height_not_known_because: "cannot stand",
    });
    expect(line).toContain(`${STRINGS.nuWeightWhy}: in traction`);
    expect(line).toContain(`${STRINGS.nuHeightWhy}: cannot stand`);
    expect(line).not.toContain("kg (Measured)");
  });

  it("says the answer first, then the numbers and that one was not measured", () => {
    expect(appliedText(MET)).toBe(
      "The criteria for malnutrition are met · at least moderate · body mass index 21 · weight change -9% in 91 days · from a weight that was not measured",
    );
  });

  it("says what could not be told, by name, and that weights do not fit", () => {
    const said = appliedText({
      ...MET,
      outcome: "unknown",
      stage: null,
      bmi: null,
      weight_change: {
        state: "check",
        percent: null,
        days: null,
        estimated: null,
      },
      missing: ["weight-loss", "inflammation", "something-new"],
    });
    expect(said).toBe(
      "The criteria cannot be judged · cannot be told: Weight loss, Inflammation, something-new · The weights do not fit together: weigh again",
    );
  });
});

describe("what is sent", () => {
  const problem = (over: object) => {
    const built = buildNutrition({ ...nutritionFormOf(FULL), ...over });
    return "problem" in built ? built.problem : null;
  };

  it("sends back an entry unchanged as it was", () => {
    expect(buildNutrition(nutritionFormOf(FULL))).toEqual({ record: FULL });
  });

  it("names every question with no answer, and guesses none", () => {
    const built = buildNutrition(emptyNutrition());
    const { problem: said } = built as { problem: string };
    for (const label of [
      STRINGS.nuOn,
      STRINGS.nuWeight,
      STRINGS.nuHow,
      STRINGS.nuHeight,
      STRINGS.nuMuscle,
      STRINGS.nuIntake,
      STRINGS.nuInflammation,
    ])
      expect(said).toContain(label);
    // What may be left out is not asked for.
    expect(said).not.toContain(STRINGS.nuEarlierOn);
    expect(said).not.toContain(STRINGS.nuTool);
  });

  it("takes no word for a number, and a decimal comma for a point", () => {
    expect(problem({ weight: "about 60" })).toContain(STRINGS.nuWeight);
    expect(problem({ earlier: "heavier" })).toContain(STRINGS.nuEarlier);
    expect(
      buildNutrition({ ...nutritionFormOf(FULL), weight: "61,4" }),
    ).toEqual({ record: FULL });
  });

  it("does not drop an earlier weight or a screening result that was begun", () => {
    expect(problem({ earlierOn: "" })).toContain(STRINGS.nuEarlierOn);
    expect(problem({ earlier: "" })).toContain(STRINGS.nuEarlier);
    expect(problem({ tool: "" })).toContain(STRINGS.nuTool);
    expect(problem({ found: "" })).toContain(STRINGS.nuFound);
  });

  it("sends the reason, and not a number typed before it", () => {
    const built = buildNutrition({
      ...nutritionFormOf(FULL),
      weightKnown: false,
      weightWhy: " in traction ",
    });
    expect(built).toMatchObject({
      record: { weight_not_known_because: "in traction" },
    });
    expect(built).not.toHaveProperty("record.weight_kg");
    expect(built).not.toHaveProperty("record.weight_how");
  });
});

describe("an assessment with little known (EM-3, H-110)", () => {
  const SPARSE: NutritionRecord = {
    assessed_on: "2026-02-01",
    weight_not_known_because: "in a hoist",
    height_not_known_because: "cannot stand",
    muscle: "not-assessed",
    reduced_intake: "not-assessed",
    inflammation: "not-assessed",
    status: "entered-in-error",
  };

  it("gives the reason in the place of the number, and says that it was entered in error", () => {
    const line = nutritionLine(SPARSE);
    expect(line).toContain(`${STRINGS.nuWeightWhy}: in a hoist`);
    expect(line).toContain(`${STRINGS.nuHeightWhy}: cannot stand`);
    expect(line).toContain(STRINGS.anEnteredInError);
    expect(line).not.toMatch(/kg|cm|undefined|null/);
    expect(line).not.toContain(STRINGS.nuEarlierOn);
    expect(line).not.toContain(STRINGS.nuReference);
  });

  it("marks a reason that did not come, and a way of weighing that did not", () => {
    const bare = {
      ...SPARSE,
      weight_not_known_because: null,
      height_not_known_because: null,
    };
    expect(nutritionLine(bare)).toContain(`${STRINGS.nuWeightWhy}: ?`);
    expect(nutritionLine(bare)).toContain(`${STRINGS.nuHeightWhy}: ?`);
    expect(nutritionLine({ ...bare, weight_kg: 60 })).toContain(
      `60 kg (${STRINGS.nuHows["not-recorded"]})`,
    );
  });

  it("comes back from the form as it went in, with nothing made up", () => {
    const form = nutritionFormOf(SPARSE);
    expect(form).toEqual({
      ...emptyNutrition(),
      on: "2026-02-01",
      weightKnown: false,
      weightWhy: "in a hoist",
      heightKnown: false,
      heightWhy: "cannot stand",
      muscle: "not-assessed",
      intake: "not-assessed",
      inflammation: "not-assessed",
    });
    expect(buildNutrition(form)).toEqual({
      record: { ...SPARSE, status: "recorded" },
    });
    expect(buildNutrition({ ...form, weightWhy: " ", heightWhy: "" })).toEqual({
      problem: STRINGS.rfUnanswered.replace(
        "{fields}",
        `${STRINGS.nuWeightWhy}, ${STRINGS.nuHeightWhy}`,
      ),
    });
  });

  it("says what the criteria could not tell, and shows no number that is not there", () => {
    const unknown: Applied = {
      ...MET,
      bmi: null,
      stage: null,
      weight_change: {
        state: "changed",
        percent: null,
        days: null,
        estimated: null,
      },
      missing: ["age", "a-new-word"],
    };
    const words = appliedText(unknown);
    expect(words).toContain(
      STRINGS.nuMissing.replace("{what}", `${STRINGS.bannerAge}, a-new-word`),
    );
    expect(words).toContain("?%");
    expect(words).not.toMatch(/null|undefined/);
    expect(words).not.toContain(STRINGS.nuEstimated);
    expect(
      appliedText({
        ...unknown,
        weight_change: { ...unknown.weight_change, state: "check" },
      }),
    ).toContain(STRINGS.nuCheck);
  });
});

describe("the section", () => {
  let list: unknown;
  let assessments: Applied[];
  let asked: string[];
  beforeEach(() => {
    list = {
      entries: [{ id: "n1", patient_id: "p1", version: 1, record: FULL }],
      completeness: "whole",
    };
    assessments = [MET];
    asked = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (url: string) => {
        asked.push(url);
        return new Response(
          JSON.stringify(
            url.endsWith("/criteria")
              ? {
                  source: {
                    title: "TITLE",
                    url: "https://example.org/",
                    read_on: "2026-12-24",
                    licence: "LICENCE",
                    reviewed_by: null,
                  },
                  assessments,
                }
              : list,
          ),
        );
      }),
    );
  });
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });
  const open = async () =>
    fireEvent.click(
      await screen.findByRole("button", { name: STRINGS.nuSays }),
    );

  it("never says that nobody assessed the person, and reads no criteria before they are asked for", async () => {
    list = { entries: [], completeness: "whole" };
    render(NutritionSection, { patientId: "p1" });
    await screen.findByText(STRINGS.nuNone);
    expect(asked).toHaveLength(1);
  });

  it("says that entries are withheld, and then not that none is recorded", async () => {
    list = { entries: [], completeness: "partial", withheld: 1 };
    render(NutritionSection, { patientId: "p1" });
    await screen.findByText(STRINGS.rhWithheld.replace("{n}", "1"));
    expect(document.body.textContent).not.toContain(STRINGS.nuNone);
  });

  it("shows what the criteria say with where they are from, that nobody reviewed them and that it is no diagnosis", async () => {
    render(NutritionSection, { patientId: "p1" });
    await open();
    await screen.findByText(STRINGS.vxNotReviewed);
    const page = document.body.textContent ?? "";
    for (const words of [
      STRINGS.nuOutcomes.met,
      STRINGS.nuNotDiagnosis,
      "TITLE",
      "LICENCE",
      "https://example.org/",
    ])
      expect(page).toContain(words);
  });

  it("does not show an answer about another version beside this one", async () => {
    assessments = [{ ...MET, version: 2 }];
    render(NutritionSection, { patientId: "p1" });
    await open();
    await screen.findByText(STRINGS.vxNotReviewed);
    expect(document.body.textContent).not.toContain(STRINGS.nuOutcomes.met);
  });

  it("keeps nothing of the last patient", async () => {
    const { rerender } = render(NutritionSection, { patientId: "p1" });
    await open();
    await screen.findByText(STRINGS.vxNotReviewed);
    list = { entries: [], completeness: "whole" };
    await rerender({ patientId: "p2" });
    await screen.findByText(STRINGS.nuNone);
    expect(document.body.textContent).not.toContain("a tool");
    expect(document.body.textContent).not.toContain(STRINGS.vxNotReviewed);
  });
});
