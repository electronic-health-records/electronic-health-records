import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/svelte";
import { afterEach, expect, it, vi } from "vitest";
import SuspicionView from "../../src/lib/SuspicionView.svelte";
import { STRINGS } from "../../src/lib/strings";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

// RS-1, H-018: a refused correction must not look like a saved one.
it("keeps saying that a correction was refused, after the newer version is read", async () => {
  let version = 1;
  vi.stubGlobal(
    "fetch",
    vi.fn(async (_url: string, init?: RequestInit) => {
      if (init?.method === "PUT") {
        version = 2;
        return Response.json({}, { status: 409 });
      }
      return Response.json({
        current: {
          version,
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
            instruction: `instruction ${version}`,
            targets: [],
            no_target_reason: null,
            subtype: null,
          },
        },
        open: true,
        carried_forward: false,
        outcome: null,
        outcomes_in_error: [],
      });
    }),
  );
  render(SuspicionView, {
    patientId: "p1",
    referralId: "r1",
    entryZone: "UTC",
  });
  await screen.findByText(STRINGS.amendSuspicionTitle);
  await fireEvent.click(
    screen.getByLabelText(STRINGS.raiseToldYes, { selector: "input" }),
  );
  await fireEvent.input(screen.getByLabelText(STRINGS.amendSuspicionReason), {
    target: { value: "told in clinic" },
  });
  await fireEvent.click(
    screen.getByRole("button", { name: STRINGS.amendSuspicionSend }),
  );
  await waitFor(() =>
    expect(document.body.textContent).toContain("instruction 2"),
  );
  expect(screen.getByText(STRINGS.referralChanged)).toBeTruthy();
});
