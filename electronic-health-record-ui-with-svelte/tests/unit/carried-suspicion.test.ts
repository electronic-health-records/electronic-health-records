import { cleanup, render, screen, within } from "@testing-library/svelte";
import { afterEach, expect, it, vi } from "vitest";
import ReferralsSection from "../../src/lib/ReferralsSection.svelte";
import { STRINGS } from "../../src/lib/strings";

vi.mock("$app/state", () => ({
  page: {
    params: { id: "p1" },
    data: { locale: "en-001" },
    url: new URL("http://x/en-001/patients/p1"),
  },
}));

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

it.each([
  { ids: ["first"] },
  { ids: ["first", "second"] },
  { ids: ["first", "second", "third"] },
])(
  "keeps the source read-only and links only to a unique replacement on the chart $ids",
  async ({ ids }) => {
    const referrals = ids.map((id, i) => ({
      id,
      author: "dr",
      version: 1,
      recorded_at: "2026-11-09T10:00:00Z",
      patient_id: "p1",
      state: i ? "requested" : "redirected",
      next: [],
      referral: {
        recipient: id,
        reason: "review",
        question: "assess",
        priority: "urgent",
        replaces: i ? "first" : null,
      },
    }));
    const history = (carried: boolean) => ({
      current: {
        version: 1,
        suspicion: {
          condition: "Example",
          patient_told: "not-told",
          point_of_suspicion: "2026-11-09T09:30:00Z",
        },
        plan: {
          pathway: "demo",
          version: 1,
          title: "Demo",
          approved: false,
          latest_version: 1,
          clock_from: "point-of-suspicion",
          clock_start: "2026-11-09T09:30:00Z",
          time_zone: "UTC",
          priority: "urgent",
          instruction: carried ? "old plan" : "new plan",
          targets: [],
          no_target_reason: null,
          subtype: null,
        },
      },
      open: !carried,
      carried_forward: carried,
      outcome: null,
      outcomes_in_error: [],
    });
    vi.stubGlobal(
      "fetch",
      vi.fn(async (url: string) =>
        Response.json(
          url.endsWith("/referrals")
            ? { referrals }
            : history(url.endsWith("/first/suspicion")),
        ),
      ),
    );
    render(ReferralsSection, { patientId: "p1" });
    const old = within(
      (await screen.findByText(STRINGS.suspicionCarried)).closest("li")!,
    );
    if (ids.length === 2) {
      expect(old.getByRole("link").getAttribute("href")).toBe(
        "#referral-second",
      );
    } else {
      expect(old.queryByRole("link")).toBeNull();
    }
    expect(old.getByText(STRINGS.suspicionToldNo)).toBeTruthy();
    for (const words of [
      STRINGS.endTitle,
      STRINGS.amendSuspicionTitle,
      STRINGS.suspicionOpen,
      STRINGS.raiseTitle,
      STRINGS.errorTitle,
    ]) {
      expect(old.queryByText(words)).toBeNull();
    }
    expect(screen.queryByText(/old plan/)).toBeNull();
    if (ids.length !== 2) return;
    const current = within(
      (await screen.findByText(STRINGS.suspicionOpen)).closest("li")!,
    );
    expect(current.getByText(STRINGS.endTitle)).toBeTruthy();
    expect(current.getByText(STRINGS.amendSuspicionTitle)).toBeTruthy();
    expect(current.getByText(/new plan/)).toBeTruthy();
  },
);
