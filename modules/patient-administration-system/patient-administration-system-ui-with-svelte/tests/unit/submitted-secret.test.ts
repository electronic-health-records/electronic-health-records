// A submitted secret never comes back in a page (FH-10): a sign-in that fails goes to an address, and leaves a line in the
// log, that hold neither the one-time code nor the state; and a link page's answer does not hold its token.
import { isRedirect } from "@sveltejs/kit";
import { afterEach, describe, expect, it, vi } from "vitest";

const takeTransaction = vi.hoisted(() => vi.fn());
vi.mock("#lib/server/config.js", async (original) => ({
  ...(await original<object>()),
  oidcConfig: () => ({
    issuer: "https://idp.example",
    clientId: "ui",
    clientSecret: "MARKER-client",
    scopes: "openid",
  }),
}));
vi.mock("#lib/server/session-store-instance.js", () => ({ sessions: () => ({ takeTransaction }) }));
vi.mock("#lib/server/oidc-session.js", async (original) => ({
  ...(await original<object>()),
  providerMetadata: async () => ({ issuer: "https://idp.example", token_endpoint: "https://idp.example/token" }),
}));
import { GET } from "../../src/routes/signin/oidc/callback/+server";
import { actions as offer } from "../../src/routes/o/[token]/+page.server";
import { actions as reply } from "../../src/routes/r/[token]/+page.server";

afterEach(() => vi.restoreAllMocks());

const tx = {
  verifier: "MARKER-verifier",
  redirectUri: "https://ui/cb",
  nonce: "MARKER-nonce",
  locale: "en-001",
  returnTo: "/",
};

async function callback(query: string, bound: string, fetch: unknown) {
  const url = new URL(`https://ui.example/signin/oidc/callback?${query}`);
  const cookies = { get: () => bound, set: vi.fn(), delete: vi.fn() };
  const event = { url, cookies, fetch, locals: {} } as unknown as Parameters<typeof GET>[0];
  return Promise.resolve(GET(event)).catch((e: unknown) => e);
}

describe("a sign-in that fails", () => {
  const echoes = async () => new Response('{"error":"invalid_grant","error_description":"MARKER"}', { status: 400 });
  const down = async () => Promise.reject(new Error("no route: MARKER"));
  it.each([
    ["no such sign-in", null, "code=MARKER-code&state=MARKER-state", echoes, 0],
    ["the provider said no", tx, "error=access_denied&error_description=MARKER&state=MARKER-state", echoes, 0],
    ["no code", tx, "state=MARKER-state", echoes, 0],
    ["the code is refused", tx, "code=MARKER-code&state=MARKER-state", echoes, 1],
    ["the provider is unreachable", tx, "code=MARKER-code&state=MARKER-state", down, 1],
  ])("repeats nothing it was sent: %s", async (_, found, query, answer, asked) => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    takeTransaction.mockResolvedValue(found);
    const fetch = vi.fn(answer);
    const thrown = await callback(query, "MARKER-state", fetch);
    expect(fetch).toHaveBeenCalledTimes(asked);
    if (!isRedirect(thrown)) throw new Error("expected a redirect", { cause: thrown });
    expect(thrown.location).toMatch(/^\/en-001\/signin\?error=(failed|denied)$/);
    expect(warn).toHaveBeenCalledOnce();
    expect(JSON.stringify(warn.mock.calls)).not.toContain("MARKER");
  });
});

describe("a link page's answer", () => {
  const token = "ab".repeat(32);
  const each = [...Object.entries(reply), ...Object.entries(offer)];
  it.each(each)("does not hold its token or what was typed: %s", async (_, action) => {
    for (const status of [200, 400, 404, 409, 500]) {
      const body = new URLSearchParams({ slot_id: "MARKER", barrier: "MARKER" });
      const fetch = vi.fn(async () => new Response(JSON.stringify({ status: "ok", state: "used" }), { status }));
      const request = new Request("https://ui.example/", { method: "POST", body });
      const event = { params: { token }, fetch, request } as unknown as Parameters<typeof action>[0];
      const said = JSON.stringify(await action(event));
      expect(said).not.toContain(token);
      expect(said).not.toContain("MARKER");
    }
  });
});
