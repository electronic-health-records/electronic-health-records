import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import VaccinationsSection from "../../src/lib/VaccinationsSection.svelte";
import { STRINGS } from "../../src/lib/strings";
import {
  buildVaccination,
  emptyVaccination,
  expiredWhenGiven,
  standingText,
  vaccinationFormOf,
  vaccinationLine,
  type Schedule,
  type Standing,
  type VaccinationRecord,
} from "../../src/lib/vaccinations";

const GIVEN: VaccinationRecord = {
  outcome: "given",
  vaccine: "six-in-one",
  against: ["polio", "tetanus"],
  on: "2026-02-01",
  evidence: "given-here",
  batch: "AB12",
  expires: "2026-01",
  route: "into the muscle",
  dose: "0.5 mL",
  asked: { set: "s1", live: false, answers: { "a-question": "no" } },
  status: "recorded",
};
const POLIO: Standing = {
  against: "polio",
  state: "not-yet",
  day: "2026-03-01",
  why: null,
  counted: ["2026-02-01"],
  not_counted: [],
  note: "NOTE",
  source: "SOURCE",
};
const SCHEDULE: Schedule = {
  worked_out_on: "2026-02-10",
  schedule: {
    id: "s1",
    title: "TITLE",
    publisher: "PUBLISHER",
    read_on: "2026-12-23",
    licence: "LICENCE",
    reviewed_by: null,
    not_covered: ["LEFT OUT"],
    documents: [{ title: "DOC", edition: "ED", url: "https://example.org/" }],
    questions: [
      { id: "q-all", text: "Q-ALL", live_only: false, source: "x" },
      { id: "q-live", text: "Q-LIVE", live_only: true, source: "x" },
    ],
  },
  stopped: null,
  standing: [POLIO],
  questions_found: [{ id: "v1", finding: "stop" }],
};

describe("a vaccination in words (RC-5, H-109)", () => {
  it("says what happened before the vaccine, so that one not given never reads as given", () => {
    const line = vaccinationLine({
      ...GIVEN,
      outcome: "not-given",
      because: "a fever",
      batch: null,
      expires: null,
    });
    expect(line.startsWith("Not given 2026-02-01 · six-in-one")).toBe(true);
    expect(line).toContain("a fever");
    expect(vaccinationLine(GIVEN)).toContain("Polio, Tetanus");
    expect(
      vaccinationLine({ ...GIVEN, on: null, on_not_known_because: "lost" }),
    ).toContain(`(${STRINGS.vxOnNotKnown}: lost)`);
  });

  it("says that a vial had expired, a month being good to its end, and says nothing when it cannot be told", () => {
    expect(expiredWhenGiven(GIVEN)).toBe(true);
    expect(expiredWhenGiven({ ...GIVEN, expires: "2026-02" })).toBe(false);
    expect(expiredWhenGiven({ ...GIVEN, expires: "2026-01-31" })).toBe(true);
    expect(expiredWhenGiven({ ...GIVEN, expires: "2026-02-01" })).toBe(false);
    expect(expiredWhenGiven({ ...GIVEN, expires: null })).toBeNull();
    expect(vaccinationLine(GIVEN)).toContain(STRINGS.vxExpired);
  });

  it("says why it cannot be told, and which doses do not count", () => {
    expect(standingText(POLIO)).toBe(
      "not before 2026-03-01 · doses counted: 1",
    );
    expect(
      standingText({
        ...POLIO,
        state: "unknown",
        day: null,
        why: "nothing-recorded",
        counted: [],
        not_counted: [{ on: "2026-02-01", why: "reported" }],
      }),
    ).toBe(
      "not known · nothing is recorded · doses counted: 0 · doses not counted: 1",
    );
  });
});

describe("a vaccination with little known (RC-5, H-109)", () => {
  const SPARSE: VaccinationRecord = {
    outcome: "none-before",
    on_not_known_because: "asked by telephone",
    evidence: "reported",
    because: "the parent says so",
    status: "entered-in-error",
  };

  it("says that it was entered in error, and names no vaccine and no disease", () => {
    const line = vaccinationLine(SPARSE);
    expect(line).toContain(`(${STRINGS.vxOnNotKnown}: asked by telephone)`);
    expect(line).toContain(STRINGS.anEnteredInError);
    expect(line).not.toMatch(/undefined|null/);
    expect(line).not.toContain(STRINGS.vxBatch);
    expect(
      vaccinationLine({ ...SPARSE, on_not_known_because: null }),
    ).toContain(`(${STRINGS.vxOnNotKnown}: ?)`);
    expect(standingText({ ...POLIO, day: null })).toContain("?");
  });

  it("keeps the reasons for a day and a batch that nobody knows, through the form and back", () => {
    const given: VaccinationRecord = {
      outcome: "given",
      vaccine: "six-in-one",
      against: ["polio"],
      on_not_known_because: "the card is lost",
      evidence: "given-here",
      batch_not_recorded_because: "the box was thrown away",
      site: "left thigh",
      status: "recorded",
    };
    const line = vaccinationLine(given);
    expect(line).toContain(
      `${STRINGS.vxBatchNotKnown}: the box was thrown away`,
    );
    expect(line).toContain("left thigh");
    const form = vaccinationFormOf(given);
    expect(form).toMatchObject({ dayKnown: false, batchKnown: false });
    expect(buildVaccination(form, null, given)).toEqual({ record: given });
    expect(
      buildVaccination({ ...form, onNotKnown: " ", batchNotKnown: "" }, null),
    ).toEqual({
      problem: STRINGS.rfUnanswered.replace(
        "{fields}",
        `${STRINGS.vxOnNotKnown}, ${STRINGS.vxBatchNotKnown}`,
      ),
    });
  });

  it("makes nothing up for the form", () => {
    expect(vaccinationFormOf(SPARSE)).toEqual({
      ...emptyVaccination(),
      outcome: "none-before",
      dayKnown: false,
      onNotKnown: "asked by telephone",
      evidence: "reported",
      because: "the parent says so",
    });
  });
});

describe("what is sent", () => {
  const filled = () => ({
    ...emptyVaccination(),
    outcome: "given" as const,
    vaccine: " v ",
    against: ["polio" as const],
    on: "2026-02-01",
    evidence: "given-here" as const,
    batch: "AB12",
  });

  it("names every question with no answer, and guesses none", () => {
    const built = buildVaccination(emptyVaccination(), null);
    expect(built).toHaveProperty("problem");
    const { problem } = built as { problem: string };
    for (const label of [
      STRINGS.vxOutcome,
      STRINGS.vxVaccine,
      STRINGS.vxAgainst,
      STRINGS.vxOn,
      STRINGS.implantSource,
    ])
      expect(problem).toContain(label);
    expect(buildVaccination({ ...filled(), batch: "" }, null)).toHaveProperty(
      "problem",
    );
  });

  it("does not send what does not arise for this outcome", () => {
    expect(
      buildVaccination(
        { ...filled(), outcome: "none-before", because: "the parent says so" },
        null,
      ),
    ).toEqual({
      record: {
        outcome: "none-before",
        on: "2026-02-01",
        evidence: "given-here",
        because: "the parent says so",
        status: "recorded",
      },
    });
  });

  it("sends the answers given, leaves out one not asked, and asks whether the vaccine is live", () => {
    const asking = {
      ...filled(),
      asking: true,
      answers: { "q-all": "no" as const, "q-live": "yes" as const },
    };
    expect(buildVaccination(asking, SCHEDULE.schedule)).toEqual({
      problem: STRINGS.rfUnanswered.replace("{fields}", STRINGS.vxLive),
    });
    expect(
      buildVaccination({ ...asking, live: "no" }, SCHEDULE.schedule),
    ).toMatchObject({
      record: { asked: { set: "s1", live: false, answers: { "q-all": "no" } } },
    });
    expect(
      buildVaccination(
        { ...asking, live: "yes", answers: {} },
        SCHEDULE.schedule,
      ),
    ).toMatchObject({ record: { asked: { live: true, answers: {} } } });
  });

  it("sends back what the form does not ask when an entry is changed", () => {
    expect(buildVaccination(vaccinationFormOf(GIVEN), null, GIVEN)).toEqual({
      record: GIVEN,
    });
  });
});

describe("the section", () => {
  let list: unknown;
  let schedule: unknown;
  let asked: string[];
  beforeEach(() => {
    list = {
      entries: [{ id: "v1", patient_id: "p1", version: 1, record: GIVEN }],
      completeness: "whole",
    };
    schedule = SCHEDULE;
    asked = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (url: string) => {
        asked.push(url);
        return new Response(
          JSON.stringify(url.endsWith("/schedule") ? schedule : list),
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
      await screen.findByRole("button", { name: STRINGS.vxStanding }),
    );

  it("never says that a person has had none, and does not read the schedule before it is asked for", async () => {
    list = { entries: [], completeness: "whole" };
    render(VaccinationsSection, { patientId: "p1" });
    await screen.findByText(STRINGS.vxNone);
    expect(asked).toHaveLength(1);
  });

  it("says that entries are withheld, and then not that none is recorded", async () => {
    list = { entries: [], completeness: "partial", withheld: 2 };
    render(VaccinationsSection, { patientId: "p1" });
    await screen.findByText(STRINGS.rhWithheld.replace("{n}", "2"));
    expect(document.body.textContent).not.toContain(STRINGS.vxNone);
  });

  it("shows where the figures are from, that nobody reviewed them, and what they leave out", async () => {
    render(VaccinationsSection, { patientId: "p1" });
    await open();
    await screen.findByText(STRINGS.vxNotReviewed);
    const page = document.body.textContent ?? "";
    for (const words of [
      "not before 2026-03-01",
      "NOTE",
      "SOURCE",
      "LEFT OUT",
      "DOC",
      "LICENCE",
      STRINGS.vxStandingIntro,
      STRINGS.vxFound.stop,
    ])
      expect(page).toContain(words);
  });

  it.each([
    [
      "no schedule is switched on",
      { schedule: null, standing: [] },
      "vxNoSchedule",
    ],
    [
      "the person has died",
      { stopped: "death-recorded", standing: [] },
      "vxStopped",
    ],
  ] as const)(
    "works nothing out when %s, and says so",
    async (_, over, key) => {
      schedule = { ...SCHEDULE, ...over };
      render(VaccinationsSection, { patientId: "p1" });
      await open();
      await screen.findByText(STRINGS[key]);
      expect(document.querySelector("dl")).toBeNull();
    },
  );

  it("asks a question about live vaccines only for a live one", async () => {
    render(VaccinationsSection, { patientId: "p1" });
    await fireEvent.click(await screen.findByLabelText(STRINGS.vxAsk));
    await screen.findByLabelText("Q-ALL");
    expect(screen.queryByLabelText("Q-LIVE")).toBeNull();
    await fireEvent.change(screen.getByLabelText(STRINGS.vxLive), {
      target: { value: "yes" },
    });
    await waitFor(() => screen.getByLabelText("Q-LIVE"));
  });

  it("keeps nothing of the last patient", async () => {
    const { rerender } = render(VaccinationsSection, { patientId: "p1" });
    await open();
    await screen.findByText(STRINGS.vxNotReviewed);
    list = { entries: [], completeness: "whole" };
    await rerender({ patientId: "p2" });
    await screen.findByText(STRINGS.vxNone);
    expect(document.body.textContent).not.toContain("six-in-one");
    expect(document.body.textContent).not.toContain(STRINGS.vxNotReviewed);
  });
});
