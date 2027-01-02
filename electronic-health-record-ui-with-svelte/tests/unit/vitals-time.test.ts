import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { STRINGS } from "../../src/lib/strings";
import VitalsSection from "../../src/lib/VitalsSection.svelte";

vi.mock("$app/state", () => ({
  page: {
    params: { id: "p1" },
    data: { locale: "en-001" },
    url: new URL("http://x/en-001/patients/p1"),
  },
}));

// AD-19, H-087: London is on summer time here, an hour ahead of UTC.
describe("the time of a new vital sign", () => {
  let sent: string[];
  let status: number;
  let observations: unknown[];
  beforeEach(() => {
    vi.useFakeTimers({ now: Date.parse("2026-07-01T08:00:20Z") });
    sent = [];
    status = 201;
    observations = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (_url: string, init: RequestInit) => {
        if (init.method !== "POST" && init.method !== "PUT")
          return new Response(JSON.stringify({ observations }));
        const body = JSON.parse(init.body as string) as {
          observation: { effective_at: string };
        };
        sent.push(body.observation.effective_at);
        return new Response("{}", { status });
      }),
    );
  });
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  const open = async () => {
    render(VitalsSection, {
      patientId: "p1",
      siteZone: "Europe/London",
      entryZone: "Europe/London",
    });
    await pass(0);
  };
  const pass = (minutes: number) =>
    vi.advanceTimersByTimeAsync(minutes * 60_000);
  const field = () => screen.getByLabelText<HTMLInputElement>(/^Measured at/);
  const enter = async (button = STRINGS.vitalSubmit) => {
    await fireEvent.input(screen.getByLabelText(/^Value/), {
      target: { value: "120" },
    });
    await fireEvent.click(screen.getByRole("button", { name: button }));
    await pass(0);
  };

  it("is when it is recorded, not when the chart was opened", async () => {
    await open();
    expect(field().value).toBe("2026-07-01T09:00");
    await pass(40);
    expect(field().value).toBe("2026-07-01T09:40");
    await enter();
    // And again after a save: the form starts a new entry.
    await pass(15);
    await enter();
    expect(sent).toEqual(["2026-07-01T08:40:00Z", "2026-07-01T08:55:00Z"]);
  });

  it("does not move under someone in the field, and is still right when it is sent", async () => {
    await open();
    field().focus();
    await pass(10);
    expect(field().value).toBe("2026-07-01T09:00");
    await enter();
    expect(sent).toEqual(["2026-07-01T08:10:00Z"]);
  });

  it("stays as it was typed, even typed as it stood", async () => {
    await open();
    for (const typed of ["2026-07-01T09:00", "2026-07-01T07:30"]) {
      await fireEvent.input(field(), { target: { value: typed } });
      await pass(40);
      expect(field().value).toBe(typed);
    }
    await enter();
    expect(sent).toEqual(["2026-07-01T06:30:00Z"]);
  });

  it("is the same when a form is sent again after its answer was lost", async () => {
    await open();
    await pass(5);
    status = 503;
    await enter();
    await pass(3);
    status = 201;
    await enter();
    expect(sent).toEqual(["2026-07-01T08:05:00Z", "2026-07-01T08:05:00Z"]);
  });

  it("never moves in a correction, which keeps the instant on record", async () => {
    observations = [
      {
        id: "o1",
        patient_id: "p1",
        site_zone: "Europe/London",
        flag: null,
        version: 1,
        code: "8867-4",
        value: 72,
        unit: "/min",
        status: "final",
        effective_at: "2026-07-01T06:15:42Z",
        author: "dr-a",
        recorded_at: "2026-07-01T06:16:00Z",
      },
    ];
    await open();
    await fireEvent.click(
      screen.getByRole("button", { name: STRINGS.vitalCorrect }),
    );
    await pass(40);
    expect(field().value).toBe("2026-07-01T07:15");
    await fireEvent.input(document.querySelector("#vs-fix-why")!, {
      target: { value: "misread" },
    });
    await enter(STRINGS.vitalCorrectSubmit);
    expect(sent).toEqual(["2026-07-01T06:15:42Z"]);
  });
});
