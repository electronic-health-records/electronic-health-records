import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import { goto } from "$app/navigation";
import Registration from "../../src/routes/patients/new/+page.svelte";
import { STRINGS } from "../../src/lib/strings";

vi.mock("$app/state", () => ({ page: { data: { locale: "en-001" } } }));
vi.mock("$app/navigation", () => ({ goto: vi.fn() }));

const duplicate = () =>
  Response.json(
    { candidates: [{ restricted: true }], candidates_cut: true },
    { status: 409 },
  );
const enter = (label: string, value: string) =>
  fireEvent.input(screen.getByLabelText(label), { target: { value } });
const register = () =>
  screen.getByRole<HTMLButtonElement>("button", { name: STRINGS.register });
const anyway = () =>
  screen.getByRole<HTMLButtonElement>("button", {
    name: STRINGS.registerAnyway,
  });
const ready = () => waitFor(() => expect(register().disabled).toBe(false));

async function start() {
  const fetcher = vi.fn(async (_url: string, _init: RequestInit) =>
    duplicate(),
  );
  vi.stubGlobal("fetch", fetcher);
  render(Registration);
  await enter(STRINGS.family, "Smith");
  return fetcher;
}

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  vi.clearAllMocks();
});

describe("a registration override belongs to one duplicate review (H-002)", () => {
  it("requires a fresh reason when the same registration is checked again", async () => {
    const fetcher = await start();
    await fireEvent.click(register());
    await ready();
    await enter(STRINGS.overrideReason, "First review");
    await fireEvent.click(register());
    await ready();
    screen.getByText(STRINGS.restrictedCandidate);
    expect(
      screen.getByLabelText<HTMLTextAreaElement>(STRINGS.overrideReason).value,
    ).toBe("");
    await fireEvent.click(anyway());
    await screen.findByText(STRINGS.overrideNeeded);
    expect(fetcher).toHaveBeenCalledTimes(2);
  });

  it("removes a restricted comparison, truncation warning and reason prompt on an edit", async () => {
    const fetcher = await start();
    await fireEvent.click(register());
    await ready();
    screen.getByText(STRINGS.candidatesCut);
    await fireEvent.click(anyway());
    await screen.findByText(STRINGS.overrideNeeded);
    await enter(STRINGS.reason, "Corrected history");
    for (const message of [
      STRINGS.candidatesCut,
      STRINGS.restrictedCandidate,
      STRINGS.overrideNeeded,
      STRINGS.duplicateTitle,
    ])
      expect(screen.queryByText(message)).toBeNull();
    expect(fetcher).toHaveBeenCalledTimes(1);
  });

  it("ignores an old duplicate answer even after editing away and back", async () => {
    const fetcher = await start();
    const pending = Promise.withResolvers<Response>();
    fetcher.mockReturnValueOnce(pending.promise);
    await fireEvent.click(register());
    await enter(STRINGS.family, "Jones");
    await enter(STRINGS.family, "Smith");
    expect(register().disabled).toBe(true);
    pending.resolve(duplicate());
    await ready();
    expect(screen.queryByText(STRINGS.duplicateTitle)).toBeNull();
    await fireEvent.click(register());
    await screen.findByText(STRINGS.duplicateTitle);
  });

  it("keeps the submitted reason and retry key when an override gets no answer", async () => {
    const fetcher = await start();
    await fireEvent.click(register());
    await ready();
    await enter(STRINGS.overrideReason, "Synthetic reason");
    fetcher.mockRejectedValueOnce(new TypeError("offline"));
    await fireEvent.click(anyway());
    await screen.findByText(STRINGS.saveUnknown);
    await ready();
    await fireEvent.click(anyway());
    expect(fetcher).toHaveBeenCalledTimes(3);
    const [, first, retry] = fetcher.mock.calls;
    expect(new Headers(first![1].headers).get("idempotency-key")).toBeTruthy();
    expect(JSON.parse(String(first![1].body))).toMatchObject({
      override_reason: "Synthetic reason",
    });
    expect(retry![0]).toBe(first![0]);
    expect(retry![1].body).toBe(first![1].body);
    expect(retry![1].headers).toEqual(first![1].headers);
  });

  it("keeps the uncertain-save warning if editing retires a pending override", async () => {
    const fetcher = await start();
    await fireEvent.click(register());
    await ready();
    await enter(STRINGS.overrideReason, "Synthetic reason");
    const pending = Promise.withResolvers<Response>();
    fetcher.mockReturnValueOnce(pending.promise);
    await fireEvent.click(anyway());
    await enter(STRINGS.family, "Jones");
    pending.reject(new TypeError("offline"));
    await ready();
    await enter(STRINGS.family, "Other");
    screen.getByText(STRINGS.saveUnknown);
    expect(screen.queryByText(STRINGS.duplicateTitle)).toBeNull();
    expect(fetcher).toHaveBeenCalledTimes(2);
  });

  it("still opens a registration saved while the fields were being edited", async () => {
    const fetcher = await start();
    const pending = Promise.withResolvers<Response>();
    fetcher.mockReturnValueOnce(pending.promise);
    await fireEvent.click(register());
    await enter(STRINGS.family, "Jones");
    pending.resolve(
      Response.json(
        {
          id: "p1",
          version: 1,
          author: "synthetic",
          patient: {
            names: [{ family: "Smith", given: [] }],
            identifiers: [],
            addresses: [],
            telecom: [],
          },
        },
        { status: 201 },
      ),
    );
    await ready();
    expect(goto).toHaveBeenCalledWith("/en-001/patients/p1");
  });
});
