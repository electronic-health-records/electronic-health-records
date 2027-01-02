import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/svelte";
import type { Component } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import AssessmentsSection from "../../src/lib/AssessmentsSection.svelte";
import NutritionSection from "../../src/lib/NutritionSection.svelte";
import ProblemListSection from "../../src/lib/ProblemListSection.svelte";
import ReferralsSection from "../../src/lib/ReferralsSection.svelte";
import VaccinationsSection from "../../src/lib/VaccinationsSection.svelte";
import VitalsSection from "../../src/lib/VitalsSection.svelte";
import { STRINGS } from "../../src/lib/strings";

vi.mock("$app/state", () => ({
  page: {
    params: { id: "p1" },
    data: { locale: "en-001" },
    url: new URL("http://x/en-001/patients/p1"),
  },
}));

// A reply to a save acts on whatever form is open when it arrives. While one is out, nothing opens or closes another.
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

/** Reads are answered with `list`; a write is never answered. */
const holdWrites = (list: unknown) =>
  vi.stubGlobal(
    "fetch",
    vi.fn((_url: string, init?: RequestInit) =>
      (init?.method ?? "GET") === "GET"
        ? Promise.resolve(new Response(JSON.stringify(list)))
        : new Promise<Response>(() => {}),
    ),
  );

const button = (name: string) =>
  screen.getByRole("button", { name }) as HTMLButtonElement;
const click = async (name: string) =>
  fireEvent.click(await screen.findByRole("button", { name }));
const locked = (...names: string[]) =>
  waitFor(() => {
    for (const name of names) expect(button(name).disabled, name).toBe(true);
  });
const show = (section: unknown) =>
  render(section as Component<{ patientId: string }>, { patientId: "p1" });

const entry = (record: object) => ({
  entries: [{ id: "e1", patient_id: "p1", version: 1, record }],
  completeness: "whole",
  summary: { state: "recorded" },
});

describe("while a save is out", () => {
  it("referrals: sending one leaves a note being typed on another", async () => {
    let answer: (r: Response) => void = () => {};
    const referrals = {
      referrals: [
        {
          id: "r1",
          patient_id: "p1",
          version: 1,
          author: "n",
          recorded_at: "2026-10-26T14:00:00.000000Z",
          state: "requested",
          referral: {
            recipient: "cardiology",
            reason: "a murmur",
            question: "is it new?",
            priority: "routine",
          },
          next: [{ event: "interim-note", by: "referrer", needs_note: true }],
        },
      ],
    };
    vi.stubGlobal(
      "fetch",
      vi.fn((_url: string, init?: RequestInit) =>
        (init?.method ?? "GET") === "GET"
          ? Promise.resolve(new Response(JSON.stringify(referrals)))
          : new Promise<Response>((r) => (answer = r)),
      ),
    );
    show(ReferralsSection);
    await click(
      `${STRINGS.referralEvents["interim-note"]} (${STRINGS.referralBy.replace("{by}", STRINGS.referralRoles.referrer)})`,
    );
    const note = screen.getByLabelText(
      STRINGS.referralNote,
    ) as HTMLInputElement;
    await fireEvent.input(note, { target: { value: "half typed" } });
    await fireEvent.submit(
      button(STRINGS.referralSend).closest("form") as HTMLFormElement,
    );
    answer(new Response("{}", { status: 201 }));
    await screen.findByText(STRINGS.referralSent);
    expect(
      (screen.queryByLabelText(STRINGS.referralNote) as HTMLInputElement | null)
        ?.value,
    ).toBe("half typed");
  });

  it.each([
    [
      "a problem",
      ProblemListSection,
      { title: "Asthma", certainty: "confirmed", status: "active" },
    ],
    [
      "a vaccination",
      VaccinationsSection,
      {
        outcome: "given",
        vaccine: "six-in-one",
        against: ["polio"],
        on: "2026-02-01",
        evidence: "given-here",
        batch: "AB12",
        expires: "2026-01",
        route: "into the muscle",
        dose: "0.5 mL",
        status: "recorded",
      },
    ],
    [
      "a nutrition assessment",
      NutritionSection,
      {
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
      },
    ],
  ])(
    "%s: no other change is started and this one is not closed",
    async (_name, section, record) => {
      holdWrites(entry(record));
      show(section);
      await click(STRINGS.plChange);
      await fireEvent.input(screen.getByLabelText(STRINGS.plWhy), {
        target: { value: "typo" },
      });
      await fireEvent.submit(
        button(STRINGS.rfSaveChange).closest("form") as HTMLFormElement,
      );
      await locked(STRINGS.plChange, STRINGS.rfError, STRINGS.rfCancel);
    },
  );

  it("vital signs: a correction is neither started nor cancelled", async () => {
    holdWrites({
      observations: [
        {
          id: "o1",
          patient_id: "p1",
          version: 1,
          author: "n",
          recorded_at: "2026-10-26T14:00:00.000000Z",
          site_zone: "Europe/London",
          code: "8867-4",
          value: 72,
          unit: "/min",
          effective_at: "2026-10-26T13:30:00.000000Z",
          status: "final",
          flag: null,
        },
      ],
    });
    show(VitalsSection);
    await click(STRINGS.vitalCorrect);
    const correction = button(STRINGS.vitalCorrectSubmit).closest(
      "form",
    ) as HTMLFormElement;
    await fireEvent.input(
      correction.querySelector('input[id$="-why"]') as HTMLInputElement,
      { target: { value: "typo" } },
    );
    await fireEvent.submit(correction);
    await locked(STRINGS.vitalMarkErrorCancel);
  });

  it("assessments: the form is not swapped for another", async () => {
    const form = {
      id: "skin",
      version: 1,
      title: "Skin check",
      approved_by: "",
      approved_on: "",
      question: [{ id: "intact", text: "Intact?", kind: "yes-no" }],
    };
    holdWrites({
      forms: [form],
      assessments: [
        {
          id: "a1",
          patient_id: "p1",
          version: 1,
          author: "n",
          recorded_at: "2026-12-18T09:00:00.000000Z",
          form: {
            id: "skin",
            version: 1,
            title: "Skin check",
            approved: false,
            approved_by: null,
            approved_on: null,
            latest_version: 1,
          },
          answers: [],
          late_entry: null,
          entered_in_error: null,
        },
      ],
    });
    show(AssessmentsSection);
    await click(STRINGS.rfError);
    await fireEvent.input(screen.getByLabelText(STRINGS.rfErrorWhy), {
      target: { value: "wrong patient" },
    });
    await fireEvent.submit(
      button(STRINGS.assessMark).closest("form") as HTMLFormElement,
    );
    const select = screen.getByLabelText(
      STRINGS.assessForm,
    ) as HTMLSelectElement;
    await waitFor(() => expect(select.disabled).toBe(true));
    await locked(STRINGS.rfCancel);
  });
});
