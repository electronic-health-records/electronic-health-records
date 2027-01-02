// "That time has just been taken" is said only when it has been: a fault is a fault (FR-275).
import { describe, expect, it, vi } from "vitest";

vi.mock("$app/env/private", () => ({ PAS_API_URL: "http://pas.test", PAS_API_TOKEN: "t", PAS_API_TOKEN_FILE: "" }));

const { actions } = await import("../../src/routes/r/[token]/+page.server.js");

const SLOT = "11111111-2222-3333-4444-555555555555";

/** What the rebook action answers when the PAS answers `status` and the link is still open. */
async function rebook(status: number): Promise<{ status?: number; data?: Record<string, unknown> }> {
  const form = new FormData();
  form.set("slot_id", SLOT);
  const fetch = async (input: string | URL | Request) =>
    String(input instanceof Request ? input.url : input).endsWith("/rebook")
      ? new Response("{}", { status })
      : Response.json({ success: true, data: { state: "open", starts_at: null, time_zone: "UTC" } });
  const event = {
    params: { token: "a".repeat(64) },
    request: new Request("http://ui.test/r", { method: "POST", body: form }),
    fetch,
  };
  const run = actions.rebook as unknown as (e: typeof event) => Promise<{ status?: number }>;
  return run(event);
}

describe("choosing a new time from a reply link", () => {
  it("says the time was taken for a conflict", async () => {
    expect(await rebook(409)).toMatchObject({ status: 409, data: { state: "open", retry: true } });
  });

  it("says only that it could not be done for any other failure", async () => {
    for (const status of [429, 500, 503]) {
      const answer = await rebook(status);
      expect(answer.data, String(status)).toEqual({ state: "open", failed: true });
      expect(answer.status).toBe(status === 429 ? 429 : 502);
    }
  });
});
