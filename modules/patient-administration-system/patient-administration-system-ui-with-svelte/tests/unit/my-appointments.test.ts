// A patient is shown every visit to come: a list cut at the PAS's page size is read to its end (NFR-23).
import { describe, expect, it, vi } from "vitest";

vi.mock("$app/env/private", () => ({
  PAS_API_URL: "http://pas.test",
  PAS_API_TOKEN: "t",
  PAS_API_TOKEN_FILE: "",
  PAS_TIMEZONE: "Europe/London",
}));

const { load } = await import("../../src/routes/my/appointments/+page.server.js");

const PERSON = "11111111-2222-3333-4444-555555555555";
const envelope = (data: unknown, meta?: unknown) => Response.json({ success: true, data, meta });

describe("a patient's appointments", () => {
  it("lists the visits to come from every page", async () => {
    const fetch = async (input: string | URL | Request) => {
      const url = new URL(input instanceof Request ? input.url : input);
      if (url.pathname.includes("/identity-proofings/")) return envelope({ proofed: true });
      if (url.searchParams.get("when") !== "upcoming") return envelope([]);
      if (url.searchParams.get("cursor") === "two") return envelope([{ id: "second" }]);
      return envelope([{ id: "first" }], { truncated: true, limit: 1, next: `${url.pathname}?cursor=two` });
    };
    const event = {
      locals: { oidc: { user: { sub: "p", name: "P", roles: ["patient"], personId: PERSON } }, locale: "en-gb" },
      url: new URL("http://ui.test/my/appointments"),
      fetch,
    };
    const run = load as unknown as (e: typeof event) => Promise<{ upcoming: { id: string }[] }>;
    expect((await run(event)).upcoming.map((a) => a.id)).toEqual(["first", "second"]);
  });
});
