import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import ResultsSection from "../../src/lib/ResultsSection.svelte";
import { STRINGS } from "../../src/lib/strings.js";
import {
  flagText,
  inOrder,
  RESULTS,
  valueText,
  withdrawn,
  type Interpretation,
  type ResultView,
  type SignOffState,
} from "../../src/lib/results.js";

const view = (
  id: string,
  flag: Interpretation | null,
  sign_off: SignOffState = "unsigned",
  issued = "2026-12-01T08:00:00Z",
): ResultView => ({
  current: {
    id,
    patient_id: "p",
    version: 1,
    reason: null,
    result: {
      test: "Serum potassium",
      value: "6.9",
      unit: "mmol/L",
      reference_range: null,
      interpretation: flag,
      status: "final",
      issued,
      performer: null,
    },
  },
  sign_off,
  last_sign_off: null,
  signed_version: null,
});
const ids = (v: ResultView[]) => v.map((r) => r.current.id);

describe("results and their sign-off (OR-4, H-050)", () => {
  it("puts what waits first, critical, abnormal, no flag, normal, then the newest", () => {
    const { waiting, rest } = inOrder([
      view("normal", "normal"),
      view("signed-critical", "critical", "signed"),
      view("none", null),
      view("old-abnormal", "abnormal", "unsigned", "2026-11-01T08:00:00Z"),
      view("critical", "critical", "changed-since-sign-off"),
      view("abnormal", "abnormal"),
      view("wrong", "critical", "not-applicable", "2026-12-02T08:00:00Z"),
    ]);
    expect(ids(waiting)).toEqual([
      "critical",
      "abnormal",
      "old-abnormal",
      "none",
      "normal",
    ]);
    expect(ids(rest)).toEqual(["wrong", "signed-critical"]);
  });

  it("puts one withdrawn after it was signed before the rest, and only that one (EC-3)", () => {
    const signed = { version: 1, signed_by: "dr", signed_at: "x" };
    const gone = {
      ...view("gone", "normal", "not-applicable", "2026-10-01T08:00:00Z"),
      last_sign_off: signed,
    };
    const never = view("never", "critical", "not-applicable");
    const done = { ...view("done", null, "signed"), last_sign_off: signed };
    expect(ids(inOrder([never, done, gone]).rest)[0]).toBe("gone");
    expect([never, done, gone].map(withdrawn)).toEqual([false, false, true]);
  });

  it("never reads no flag as normal, or no value as an empty space", () => {
    const r = view("a", null).current.result;
    expect(flagText(r)).toBe("no flag given, which does not mean normal");
    expect(valueText(r)).toBe("6.9 mmol/L");
    expect(valueText({ ...r, value: null })).toBe("no value reported");
  });

  it("refuses a list that holds a flag or a state it does not know (CQ-32)", () => {
    expect(RESULTS({ results: [view("a", null)] })).toBe(true);
    const odd = (over: object) => {
      const v = view("a", null);
      return RESULTS({
        results: [
          {
            ...v,
            current: { ...v.current, result: { ...v.current.result, ...over } },
          },
        ],
      });
    };
    expect(odd({ interpretation: "panic" })).toBe(false);
    expect(odd({ status: "cancelled" })).toBe(false);
    expect(
      RESULTS({ results: [{ ...view("a", null), sign_off: "maybe" }] }),
    ).toBe(false);
  });
});

describe("a sign-off belongs to the result as read (H-050)", () => {
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  const list = () => Response.json({ results: [view("r1", null)] });
  const start = async () => {
    const fetcher = vi.fn(async (_url: string, _init: RequestInit) => list());
    vi.stubGlobal("fetch", fetcher);
    const chart = render(ResultsSection, { patientId: "p" });
    await fireEvent.click(
      await screen.findByRole("button", { name: STRINGS.resSign }),
    );
    const confirm = screen.getByRole("button", { name: STRINGS.resConfirm });
    expect(fetcher).toHaveBeenCalledTimes(1);
    return { ...chart, fetcher, confirm };
  };

  it("removes the old result and controls before an access recheck returns", async () => {
    const { rerender, fetcher } = await start();
    const pending = Promise.withResolvers<Response>();
    fetcher.mockReturnValueOnce(pending.promise);
    await rerender({ refresh: "expired" });
    expect(document.body.textContent).not.toContain("Serum potassium");
    expect(
      screen.queryByRole("button", { name: STRINGS.resConfirm }),
    ).toBeNull();
    pending.resolve(Response.json({ code: "not_viewable" }, { status: 403 }));
    await screen.findByText(STRINGS.partNotViewable);
    await rerender({ refresh: "reopened" });
    await screen.findByRole("button", { name: STRINGS.resSign });
    expect(
      screen.queryByRole("button", { name: STRINGS.resConfirm }),
    ).toBeNull();
    expect(fetcher.mock.calls.map(([, init]) => init.method)).toEqual([
      "GET",
      "GET",
      "GET",
    ]);
  });

  it("never lets a later read inherit the first press, even for an unchanged result", async () => {
    const { rerender } = await start();
    await rerender({ refresh: "again" });
    await screen.findByRole("button", { name: STRINGS.resSign });
    expect(
      screen.queryByRole("button", { name: STRINGS.resConfirm }),
    ).toBeNull();
  });

  it("shows a timely signature only until the next access check", async () => {
    const { rerender, fetcher, confirm } = await start();
    const pending = Promise.withResolvers<Response>();
    fetcher
      .mockReturnValueOnce(pending.promise)
      .mockResolvedValueOnce(
        Response.json({ results: [view("r1", null, "signed")] }),
      );
    await fireEvent.click(confirm);
    for (const button of screen.getAllByRole("button"))
      expect((button as HTMLButtonElement).disabled).toBe(true);
    pending.resolve(Response.json({}, { status: 201 }));
    await screen.findByText(STRINGS.resSaved);
    expect(fetcher.mock.calls.map(([, init]) => init.method)).toEqual([
      "GET",
      "POST",
      "GET",
    ]);
    await rerender({ refresh: "again" });
    await screen.findByRole("button", { name: STRINGS.resSign });
    expect(screen.queryByText(STRINGS.resSaved)).toBeNull();
  });

  it.each(["recheck", "another patient", "return", "unmount"])(
    "ignores a late signature after %s",
    async (leave) => {
      const { rerender, unmount, fetcher, confirm } = await start();
      const pending = Promise.withResolvers<Response>();
      fetcher.mockReturnValueOnce(pending.promise);
      await fireEvent.click(confirm);
      expect(fetcher.mock.calls[1]?.[0]).toMatch(
        /patients\/p\/results\/r1\/sign-off$/,
      );
      expect(fetcher.mock.calls[1]?.[1].method).toBe("POST");
      if (leave === "unmount") unmount();
      else {
        if (leave === "recheck") await rerender({ refresh: "again" });
        else {
          await rerender({ patientId: "q" });
          if (leave === "return") await rerender({ patientId: "p" });
        }
        await screen.findByRole("button", { name: STRINGS.resSign });
      }
      const calls = fetcher.mock.calls.length;
      pending.resolve(Response.json({}, { status: 201 }));
      await new Promise((resolve) => setTimeout(resolve, 0));
      expect(screen.queryByText(STRINGS.resSaved)).toBeNull();
      expect(fetcher).toHaveBeenCalledTimes(calls);
    },
  );
});
