import { cleanup, render, screen, waitFor } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import EmergencyPage from "../../src/routes/patients/[id]/emergency/+page.svelte";
import { STRINGS } from "../../src/lib/strings";

// H-046, H-108. The emergency sheet with only the network and the address replaced.
vi.mock("$app/state", () => ({
  page: {
    params: { id: "p1" },
    data: { locale: "en-001" },
    url: new URL("http://x/en-001/patients/p1/emergency"),
  },
}));

const PATIENT = {
  id: "p1",
  version: 4,
  author: "dr-a",
  site_time_zone: "UTC",
  site_time_zone_set: true,
  photo_version: null,
  photo_record_version: 2,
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

let death: { status: number; body: unknown };
beforeEach(() => {
  death = { status: 200, body: {} };
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string) => {
      const reply = (status: number, body: unknown) =>
        new Response(JSON.stringify(body), { status });
      if (url === "/api/proxy/api/patients/p1") return reply(200, PATIENT);
      if (url === "/api/proxy/api/patients/p1/death")
        return reply(death.status, death.body);
      return reply(404, {});
    }),
  );
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const shown = async () => {
  render(EmergencyPage);
  await screen.findByText(/RIVERS/);
};

describe("the emergency sheet and a death (H-046)", () => {
  it("says that a death is reported", async () => {
    death.body = {
      answer: "asserted",
      confirmed: false,
      status: "reported",
      dates_differ: false,
      holds_contact: true,
      occurred: "2026-12-30",
    };
    await shown();
    await waitFor(() =>
      expect(document.body.textContent).toContain(STRINGS.bannerDeathReported),
    );
  });

  it("says that it could not be checked, and never nothing", async () => {
    death = { status: 500, body: {} };
    await shown();
    expect(await screen.findByText(STRINGS.bannerDeathUnknown)).toBeTruthy();
  });
});
