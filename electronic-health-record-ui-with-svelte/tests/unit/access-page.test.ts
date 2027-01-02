import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { STRINGS } from "../../src/lib/strings";
import AccessPage from "../../src/routes/patients/[id]/access/+page.svelte";

vi.mock("$app/state", () => ({
  page: {
    params: { id: "p1" },
    data: { locale: "en-001" },
    url: new URL("http://x/en-001/patients/p1/access"),
  },
}));

const PATIENT = {
  id: "p1",
  version: 1,
  author: "dr-a",
  photo_version: null,
  photo_record_version: 0,
  replaces: [],
  merges: [],
  patient: {
    names: [{ family: "Rivers", given: ["Morgan"] }],
    birth_date: "1980-02-14",
    identifiers: [],
    addresses: [],
    telecom: [],
  },
};
const RELATIONSHIP = {
  id: "r1",
  patient_id: "p1",
  version: 3,
  author: "admin",
  relationship: { subject: "sub-1", kind: "care-team", status: "active" },
};
const CONSENT = {
  id: "c1",
  patient_id: "p1",
  version: 5,
  author: "admin",
  from_merged_record: false,
  consent: {
    kind: "general",
    status: "active",
    // Not yet told what it does not stop, so the button that records it is drawn.
    provisions: [
      {
        effect: "deny",
        actors: [],
        purposes: [],
        resources: [],
        labels: [],
      },
    ],
  },
};

// AD-20, H-006: who may see a record is changed only for a patient who is known, and each change has its own reason.
describe("the access page", () => {
  let patientStatus: number;
  let sent: { method: string; url: string; body: Record<string, unknown> }[];
  beforeEach(() => {
    patientStatus = 200;
    sent = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (url: string, init: RequestInit = {}) => {
        const method = init.method ?? "GET";
        const answer = (status: number, body: unknown) =>
          new Response(JSON.stringify(body), { status });
        if (method !== "GET") {
          sent.push({ method, url, body: JSON.parse(init.body as string) });
          return answer(200, url.includes("consents") ? CONSENT : RELATIONSHIP);
        }
        if (url.endsWith("/relationships"))
          return answer(200, { relationships: [RELATIONSHIP] });
        if (url.endsWith("/consents"))
          return answer(200, { consents: [CONSENT] });
        if (url.endsWith("/p1"))
          return answer(patientStatus, patientStatus === 200 ? PATIENT : {});
        return answer(403, {});
      }),
    );
  });
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  const button = (name: string) =>
    screen.getByRole<HTMLButtonElement>("button", { name });
  const writes = [
    STRINGS.relEnd_,
    STRINGS.relAdd,
    STRINGS.consentWithdraw,
    STRINGS.consentMistake,
    STRINGS.consentAdd,
    STRINGS.consentToldNow,
  ];
  const open = async () => {
    render(AccessPage);
    await screen.findByRole("button", { name: STRINGS.relEnd_ });
    await screen.findByRole("button", { name: STRINGS.consentWithdraw });
  };

  it("changes nothing while who the patient is could not be read, and says so", async () => {
    patientStatus = 503;
    await open();
    await screen.findByText(STRINGS.accessWhoFailed);
    for (const name of writes) expect(button(name).disabled, name).toBe(true);
    patientStatus = 200;
    await fireEvent.click(button(STRINGS.dataReadAgain));
    await screen.findByRole("region", { name: STRINGS.bannerLabel });
    expect(screen.queryByText(STRINGS.accessWhoFailed)).toBeNull();
    for (const name of writes) expect(button(name).disabled, name).toBe(false);
  });

  it("lets a refusal be withdrawn when it hides who the patient is, once the reader has checked", async () => {
    patientStatus = 403;
    await open();
    const box = await screen.findByLabelText(STRINGS.accessWhoChecked);
    expect(screen.getByRole("alert").textContent).toContain("p1");
    for (const name of writes) expect(button(name).disabled, name).toBe(true);
    await fireEvent.click(box);
    for (const name of writes) expect(button(name).disabled, name).toBe(false);
  });

  it("says in the banner what came back for the allergies, not that they are still being read", async () => {
    await open();
    const banner = await screen.findByRole("region", {
      name: STRINGS.bannerLabel,
    });
    await vi.waitFor(() =>
      expect(banner.textContent).toContain(STRINGS.allergyNotShown),
    );
  });

  it("asks a reason for each change, and never sends the one typed for a new entry", async () => {
    await open();
    await screen.findByRole("region", { name: STRINGS.bannerLabel });
    await fireEvent.input(screen.getByLabelText(STRINGS.relWhy), {
      target: { value: "for the new one" },
    });
    await fireEvent.input(screen.getByLabelText(STRINGS.consentWhy), {
      target: { value: "for the new one" },
    });

    await fireEvent.click(button(STRINGS.relEnd_));
    expect(sent).toEqual([]);
    await fireEvent.input(screen.getByLabelText(STRINGS.accessChangeWhy), {
      target: { value: "left the team" },
    });
    await fireEvent.click(button(STRINGS.deathConfirm));
    await vi.waitFor(() => expect(sent).toHaveLength(1));
    expect(sent[0]!.body).toMatchObject({
      expected_version: 3,
      reason: "left the team",
      relationship: { status: "ended" },
    });

    // A withdrawal may go without a reason; what was typed elsewhere is not one.
    await vi.waitFor(() =>
      expect(button(STRINGS.consentWithdraw).disabled).toBe(false),
    );
    await fireEvent.click(button(STRINGS.consentWithdraw));
    await fireEvent.click(button(STRINGS.deathConfirm));
    await vi.waitFor(() => expect(sent).toHaveLength(2));
    expect(sent[1]!.body).toMatchObject({ consent: { status: "inactive" } });
    expect(sent[1]!.body).not.toHaveProperty("reason");
  });

  it("does not mark a consent entered in error without saying why", async () => {
    await open();
    await screen.findByRole("region", { name: STRINGS.bannerLabel });
    await fireEvent.click(button(STRINGS.consentMistake));
    await fireEvent.click(button(STRINGS.deathConfirm));
    await screen.findByText(STRINGS.vitalMarkErrorReasonNeeded);
    expect(sent).toEqual([]);
    await fireEvent.input(screen.getByLabelText(STRINGS.vitalMarkErrorWhy), {
      target: { value: "recorded on the wrong patient" },
    });
    await fireEvent.click(button(STRINGS.deathConfirm));
    await vi.waitFor(() => expect(sent).toHaveLength(1));
    expect(sent[0]!.body).toMatchObject({
      consent: { status: "entered-in-error" },
      reason: "recorded on the wrong patient",
    });
  });
});
