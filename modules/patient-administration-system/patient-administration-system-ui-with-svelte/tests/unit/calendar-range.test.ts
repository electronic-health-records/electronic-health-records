// The staff calendar loads a window of appointments, so it says which: an empty month outside it is not a
// month with nothing booked (FR-275).
import { describe, expect, it, vi } from "vitest";

vi.mock("$app/env/private", () => ({
  PAS_API_URL: "http://pas.test",
  PAS_API_TOKEN: "t",
  PAS_API_TOKEN_FILE: "",
  PAS_TIMEZONE: "Europe/London",
}));

const { load } = await import("../../src/routes/appointments/+page.server.js");

describe("the staff calendar", () => {
  it("names the first and last day it has loaded, as asked of the PAS", async () => {
    vi.useFakeTimers({ now: new Date("2026-12-15T12:00:00Z") });
    let asked: URL | undefined;
    const fetch = async (input: string | URL | Request) => {
      asked = new URL(input instanceof Request ? input.url : input);
      return Response.json({ success: true, data: [] });
    };
    const event = {
      locals: { oidc: { user: { sub: "s", name: "S", roles: ["staff"] } }, locale: "en-gb" },
      url: new URL("http://ui.test/appointments"),
      fetch,
    };
    const run = load as unknown as (e: typeof event) => Promise<{ loaded: { from: string; to: string } }>;
    const { loaded } = await run(event);
    expect(loaded).toEqual({ from: "2026-11-14", to: "2027-02-15" });
    expect(asked?.searchParams.get("from")).toBe("2026-11-14T12:00:00.000Z");
    expect(asked?.searchParams.get("to")).toBe("2027-02-15T12:00:00.000Z");
    vi.useRealTimers();
  });
});
