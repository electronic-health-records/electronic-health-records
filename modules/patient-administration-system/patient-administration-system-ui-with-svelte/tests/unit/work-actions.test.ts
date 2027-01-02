// A failed action says what failed. An outage is not "nothing open", "someone else has it" or "name taken" (FR-275).
import { describe, expect, it, vi } from "vitest";

vi.mock("$app/env/private", () => ({
  PAS_API_URL: "http://pas.test",
  PAS_API_TOKEN: "t",
  PAS_API_TOKEN_FILE: "",
  PAS_TIMEZONE: "Europe/London",
}));

const { actions } = await import("../../src/routes/work/+page.server.js");

const ITEM = "00000000-0000-0000-0000-000000000001";
const locals = { oidc: { user: { sub: "staff-1", name: "Staff", roles: ["staff"] } }, locale: "en-gb" };

/** The message key an action answers with when the PAS answers `status`. */
async function said(action: "claim" | "next" | "saveView", status: number): Promise<unknown> {
  const form = new FormData();
  form.set("item", ITEM);
  form.set("queue", "booking");
  form.set("view", "mine");
  form.set("name", "Mine");
  const event = {
    request: new Request("http://ui.test/work", { method: "POST", body: form }),
    locals,
    fetch: async () => new Response(JSON.stringify({ title: "x", status }), { status }),
  };
  const run = actions[action] as unknown as (e: typeof event) => Promise<{ data?: { messageKey?: string } }>;
  return (await run(event)).data?.messageKey;
}

describe("the work page's actions", () => {
  it("keeps its particular message for the refusal that means it", async () => {
    expect(await said("claim", 409)).toBe("work.error.taken");
    expect(await said("next", 404)).toBe("work.error.empty");
    expect(await said("saveView", 409)).toBe("work.error.name");
  });

  it("says only that it could not be done for any other failure", async () => {
    for (const action of ["claim", "next", "saveView"] as const) {
      for (const status of [403, 429, 500, 502]) {
        expect(await said(action, status), `${action} ${status}`).toBe("work.error");
      }
    }
  });
});
